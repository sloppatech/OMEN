use anyhow::Result;
use ignore::WalkBuilder;
use regex::Regex;
use std::path::{Path, PathBuf};

use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestScope {
    Global,
    Project,
}

impl IngestScope {
    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "project" => Self::Project,
            _ => Self::Global,
        }
    }

    pub fn as_label(&self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Project => "project",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestFormat {
    Auto,
    Html,
    Markdown,
    Text,
}

impl IngestFormat {
    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "html" => Self::Html,
            "markdown" | "md" => Self::Markdown,
            "text" | "txt" => Self::Text,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestCorpus {
    Default,
    ModuleSummaries,
}

impl IngestCorpus {
    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "module_summaries" | "module-summary" | "module_summaries_only" => {
                Self::ModuleSummaries
            }
            _ => Self::Default,
        }
    }

    pub fn default_krate(&self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::ModuleSummaries => Some("module_summaries"),
        }
    }
}

pub struct DocsIngestProgressMsg {
    pub files_done: usize,
    pub files_total: usize,
    pub current_file: String,
}

#[derive(Debug, Clone)]
pub struct IngestDirectoryOptions {
    pub root: PathBuf,
    pub scope: IngestScope,
    pub krate: String,
    pub format: IngestFormat,
    pub corpus: IngestCorpus,
    pub embed: bool,
    pub max_files: Option<usize>,
    pub max_bytes_per_file: usize,
    pub progress_tx: Option<tokio::sync::mpsc::UnboundedSender<DocsIngestProgressMsg>>,
}

#[derive(Debug, Clone)]
pub struct IngestReport {
    pub files_seen: usize,
    pub files_ingested: usize,
    pub docs_items_upserted: usize,
    pub embed_requested: bool,
    pub embed_enabled: bool,
    pub embed_skipped_reason: Option<String>,
    pub qdrant_healthy: Option<bool>,
    pub embedded_chunks_succeeded: usize,
    pub embedded_chunks_failed: usize,
    pub embedded_chunks_skipped_short: usize,
    pub embedded_chunks_attempted: usize,
    pub first_embed_error: Option<String>,
    pub skipped_too_large: usize,
}

fn default_should_ingest_ext(ext: Option<&std::ffi::OsStr>) -> bool {
    let Some(ext) = ext.and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "html" | "htm" | "md" | "markdown" | "txt"
    )
}

fn is_module_summary_path(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some("_module_summary.md") | Some("_crate_summary.md")
    )
}

fn should_ingest_path(opts: &IngestDirectoryOptions, path: &Path) -> bool {
    match opts.corpus {
        IngestCorpus::Default => {
            if opts.format == IngestFormat::Auto {
                default_should_ingest_ext(path.extension())
            } else {
                true
            }
        }
        IngestCorpus::ModuleSummaries => is_module_summary_path(path),
    }
}

fn select_format(opts: &IngestDirectoryOptions, path: &Path) -> IngestFormat {
    if opts.format != IngestFormat::Auto {
        return opts.format;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => IngestFormat::Html,
        "md" | "markdown" => IngestFormat::Markdown,
        "txt" => IngestFormat::Text,
        _ => IngestFormat::Text,
    }
}

fn extract_html_title(html: &str) -> Option<String> {
    static TITLE_RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = TITLE_RE.get_or_init(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
    let cap = re.captures(html)?;
    let raw = cap.get(1)?.as_str();
    let title = decode_basic_html_entities(raw).trim().to_string();
    if title.is_empty() {
        None
    } else {
        Some(title)
    }
}

fn decode_basic_html_entities(s: &str) -> String {
    // Minimal decoding for common entities found in titles.
    // (Avoids adding a dedicated HTML-entities crate.)
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

fn normalize_text(mut s: String) -> String {
    // Normalize Windows newlines and trim trailing spaces for stable chunking.
    s = s.replace("\r\n", "\n");
    let mut out = String::with_capacity(s.len());
    for line in s.lines() {
        let trimmed = line.trim_end();
        out.push_str(trimmed);
        out.push('\n');
    }
    out.trim().to_string()
}

fn html_to_text(html: &str) -> String {
    // Prefer a real HTML-to-text converter; normalize for chunking.
    let rendered = html2text::from_read(html.as_bytes(), 160);
    normalize_text(rendered)
}

fn markdown_or_text_to_text(s: &str) -> String {
    normalize_text(s.to_string())
}

fn chunk_chars(text: &str, chunk_chars: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    chars
        .chunks(chunk_chars)
        .map(|c| c.iter().collect::<String>())
        .filter(|c| !c.trim().is_empty())
        .collect()
}

fn stable_docs_payload_id(scope: &str, krate: &str, rel_path: &str, chunk_idx: usize) -> String {
    format!("docs:{}:{}:{}:{}", scope, krate, rel_path, chunk_idx)
}

pub async fn ingest_directory(
    config: &Config,
    opts: IngestDirectoryOptions,
) -> Result<IngestReport> {
    if opts.krate.trim().is_empty() {
        return Err(anyhow::anyhow!("crate label must not be empty"));
    }

    let krate_label = opts.krate.clone();
    let root = opts.root.clone();
    let root_is_file = root.is_file();
    let mut report = IngestReport {
        files_seen: 0,
        files_ingested: 0,
        docs_items_upserted: 0,
        embed_requested: opts.embed,
        embed_enabled: false,
        embed_skipped_reason: None,
        qdrant_healthy: None,
        embedded_chunks_succeeded: 0,
        embedded_chunks_failed: 0,
        embedded_chunks_skipped_short: 0,
        embedded_chunks_attempted: 0,
        first_embed_error: None,
        skipped_too_large: 0,
    };

    let scope_label = opts.scope.as_label();
    let project_id = if opts.scope == IngestScope::Project {
        crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".to_string())
    } else {
        "".to_string()
    };

    let chunk_chars_cfg = config.docs.chunk_chars.max(200).min(10_000);
    let min_embed = config.docs.min_embed_length;

    report.embed_enabled = opts.embed && config.vectordb.enabled && config.docs.embed_to_vectordb;
    if opts.embed && !report.embed_enabled {
        report.embed_skipped_reason = Some(format!(
            "Embedding disabled by config (vectordb.enabled={}, docs.embed_to_vectordb={}).",
            config.vectordb.enabled, config.docs.embed_to_vectordb
        ));
    }

    let vdb = if report.embed_enabled {
        let mut cfg = config.vectordb.clone();
        cfg.collection = config.docs.vectordb_collection.clone();
        cfg.top_k = config.docs.vectordb_top_k;
        Some(crate::vectordb::VectorDb::new(
            cfg,
            crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone()),
        ))
    } else {
        None
    };

    let mut candidates: Vec<PathBuf> = Vec::new();
    if root_is_file {
        candidates.push(root.clone());
    } else {
        let walker = WalkBuilder::new(&root)
            .hidden(false)
            .follow_links(false)
            .build();
        for entry in walker.flatten() {
            if !entry.file_type().is_some_and(|ft| ft.is_file()) {
                continue;
            }
            let p = entry.path();
            if !should_ingest_path(&opts, p) {
                continue;
            }
            candidates.push(p.to_path_buf());
            if let Some(cap) = opts.max_files {
                if candidates.len() >= cap {
                    break;
                }
            }
        }
    }

    // Send initial progress (total file count)
    if let Some(ref tx) = opts.progress_tx {
        let _ = tx.send(DocsIngestProgressMsg {
            files_done: 0,
            files_total: candidates.len(),
            current_file: String::new(),
        });
    }

    let files_total = candidates.len();
    let mut docs_entries: Vec<(String, Option<String>, String, usize)> = Vec::new();
    // (rel_path, signature, chunk_text, chunk_idx)
    for path in candidates.into_iter() {
        // Send per-file progress before processing
        if let Some(ref tx) = opts.progress_tx {
            let _ = tx.send(DocsIngestProgressMsg {
                files_done: report.files_seen,
                files_total,
                current_file: path.to_string_lossy().to_string(),
            });
        }
        report.files_seen += 1;

        let meta = std::fs::metadata(&path).ok();
        if meta
            .as_ref()
            .and_then(|m| Some(m.len() as usize))
            .is_some_and(|len| len > opts.max_bytes_per_file)
        {
            report.skipped_too_large += 1;
            continue;
        }

        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if bytes.len() > opts.max_bytes_per_file {
            report.skipped_too_large += 1;
            continue;
        }

        let raw = String::from_utf8_lossy(&bytes).to_string();
        let format = select_format(&opts, &path);

        let rel = if root_is_file {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        } else {
            path.strip_prefix(&root)
                .unwrap_or(&path)
                .to_string_lossy()
                .to_string()
        };

        let (title, text) = match format {
            IngestFormat::Html => {
                let title = extract_html_title(&raw);
                let text = html_to_text(&raw);
                (title, text)
            }
            IngestFormat::Markdown | IngestFormat::Text | IngestFormat::Auto => {
                (None, markdown_or_text_to_text(&raw))
            }
        };

        if text.trim().is_empty() {
            continue;
        }

        let chunks = chunk_chars(&text, chunk_chars_cfg);
        if chunks.is_empty() {
            continue;
        }

        report.files_ingested += 1;

        for (chunk_idx, chunk) in chunks.into_iter().enumerate() {
            let signature = title.as_ref().map(|t| {
                if chunk_idx == 0 {
                    t.clone()
                } else {
                    format!("{} (chunk {})", t, chunk_idx)
                }
            });
            docs_entries.push((rel.clone(), signature, chunk, chunk_idx));
        }
    }

    // Upsert into docs DB.
    match config.storage.backend {
        crate::config::StorageBackend::Postgres => {
            let url = config.storage.postgres.url.as_deref().ok_or_else(|| {
                anyhow::anyhow!("storage.postgres.url is required for Postgres backend")
            })?;
            let schema = config.storage.postgres.schema.clone();

            let (client, connection) = tokio::time::timeout(
                std::time::Duration::from_millis(config.storage.postgres.connect_timeout_ms),
                tokio_postgres::connect(url, tokio_postgres::NoTls),
            )
            .await
            .map_err(|_| {
                anyhow::anyhow!(
                    "Postgres connect timeout after {}ms",
                    config.storage.postgres.connect_timeout_ms
                )
            })??;
            tokio::spawn(async move {
                let _ = connection.await;
            });

            let stmt = client
                .prepare(
                    &format!(
                        r#"
                        INSERT INTO "{}".docs_items(scope, project_id, crate, path, signature, docs, url, updated_at)
                        VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
                        ON CONFLICT(scope, project_id, crate, path) DO UPDATE SET
                            signature=EXCLUDED.signature,
                            docs=EXCLUDED.docs,
                            url=EXCLUDED.url,
                            updated_at=NOW()
                        "#,
                        schema
                    ),
                )
                .await?;

            for (rel_path, signature, chunk, chunk_idx) in docs_entries.iter() {
                let path_with_chunk = format!("{}#chunk={}", rel_path, chunk_idx);
                client
                    .execute(
                        &stmt,
                        &[
                            &scope_label,
                            &project_id,
                            &opts.krate,
                            &path_with_chunk,
                            &signature,
                            &chunk,
                            &Option::<String>::None,
                        ],
                    )
                    .await?;
                report.docs_items_upserted += 1;
            }
        }
        crate::config::StorageBackend::Sqlite => {
            let target_db = match opts.scope {
                IngestScope::Project => crate::paths::project_docs_db_file_for_cwd()?,
                IngestScope::Global => crate::paths::docs_db_file()?,
            };
            crate::paths::ensure_dir(target_db.parent().unwrap_or_else(|| Path::new(".")))?;

            let entries_for_sql = docs_entries.clone();
            let krate_for_sql = opts.krate.clone();
            tokio::task::spawn_blocking(move || -> Result<usize> {
                let conn = crate::docs::open_global_db(&target_db)?;
                let mut n = 0usize;
                for (rel_path, signature, chunk, chunk_idx) in entries_for_sql.iter() {
                    let path_with_chunk = format!("{}#chunk={}", rel_path, chunk_idx);
                    crate::docs::upsert_doc_item(
                        &conn,
                        &krate_for_sql,
                        &path_with_chunk,
                        signature.as_deref(),
                        Some(chunk.as_str()),
                        None,
                        None,
                    )?;
                    n += 1;
                }
                Ok(n)
            })
            .await??;
            report.docs_items_upserted = docs_entries.len();
        }
    }

    // Optional embed to Qdrant.
    if let Some(vdb) = vdb {
        let healthy = vdb.health_check().await;
        report.qdrant_healthy = Some(healthy);
        if !healthy {
            report.embed_skipped_reason = Some(format!(
                "Qdrant health check failed for {} (collection {}).",
                config.vectordb.qdrant_url, config.docs.vectordb_collection
            ));
            return Ok(report);
        }

        // If we hit repeated errors (e.g. embeddings model unavailable), stop early to avoid a long silent run.
        const MAX_EMBED_ERRORS_BEFORE_ABORT: usize = 3;

        for (rel_path, signature, chunk, chunk_idx) in docs_entries.into_iter() {
            let base_text = match signature {
                Some(sig) if !sig.trim().is_empty() => {
                    format!("{}\n{}\n\n{}", sig, rel_path, chunk)
                }
                _ => format!("{}\n\n{}", rel_path, chunk),
            };
            if base_text.len() < min_embed {
                report.embedded_chunks_skipped_short += 1;
                continue;
            }
            let payload = serde_json::json!({
                "id": stable_docs_payload_id(scope_label, &krate_label, &rel_path, chunk_idx),
                "source": "docs",
                "scope": scope_label,
                "crate": krate_label.clone(),
                "path": rel_path,
                "chunk": chunk_idx,
                "text": base_text
            });
            let text = payload["text"].as_str().unwrap_or("").to_string();
            report.embedded_chunks_attempted += 1;
            match vdb.upsert_payload(&text, payload).await {
                Ok(()) => {
                    report.embedded_chunks_succeeded += 1;
                }
                Err(e) => {
                    report.embedded_chunks_failed += 1;
                    if report.first_embed_error.is_none() {
                        report.first_embed_error = Some(e.to_string());
                    }
                    if report.embedded_chunks_failed >= MAX_EMBED_ERRORS_BEFORE_ABORT {
                        report.embed_skipped_reason = Some(format!(
                            "Aborted embedding after {} errors (first error: {}).",
                            report.embedded_chunks_failed,
                            report.first_embed_error.clone().unwrap_or_default()
                        ));
                        break;
                    }
                }
            }
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_to_text_strips_tags_and_keeps_content() {
        let html = r#"
            <html>
              <head>
                <title>Foo &amp; Bar</title>
                <style>body{display:none}</style>
                <script>alert(1)</script>
              </head>
              <body>
                <h1>Hello</h1>
                <p>World</p>
              </body>
            </html>
        "#;
        let title = extract_html_title(html).unwrap();
        assert_eq!(title, "Foo & Bar");
        let text = html_to_text(html);
        assert!(text.contains("Hello"));
        assert!(text.contains("World"));
        assert!(!text.contains("alert(1)"));
        assert!(!text.contains("display:none"));
    }

    #[test]
    fn chunking_is_deterministic() {
        let text = "abcdefghijklmnopqrstuvwxyz";
        let chunks = chunk_chars(text, 10);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0], "abcdefghij");
        assert_eq!(chunks[1], "klmnopqrst");
        assert_eq!(chunks[2], "uvwxyz");
    }

    #[test]
    fn module_summary_corpus_filters_to_summary_files() {
        let opts = IngestDirectoryOptions {
            root: PathBuf::from("."),
            scope: IngestScope::Global,
            krate: "module_summaries".to_string(),
            format: IngestFormat::Auto,
            corpus: IngestCorpus::ModuleSummaries,
            embed: false,
            max_files: None,
            max_bytes_per_file: 1024,
            progress_tx: None,
        };

        assert!(should_ingest_path(
            &opts,
            Path::new("DOCUMENTATION/src/app/_module_summary.md")
        ));
        assert!(should_ingest_path(
            &opts,
            Path::new("DOCUMENTATION/_crate_summary.md")
        ));
        assert!(!should_ingest_path(
            &opts,
            Path::new("DOCUMENTATION/src/app/foo.md")
        ));
    }
}
