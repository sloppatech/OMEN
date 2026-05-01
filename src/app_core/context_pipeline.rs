//! Phase 4: Structured context pipeline (SCP injection).
//!
//! End-to-end call chain (high level):
//! - `app_core/agent_orchestrator.rs` calls `maybe_inject_structured_context()` before each LLM turn
//! - this calls `build_structured_context_for_query()` (GraphStore planning + optional supplements)
//! - then builds an SCP artifact via `ScpBuildTool` and renders it via `ScpLoadTool`
//! - the resulting prompt is injected into `Session` as a system message prefix
//! - a session-scoped “last SCP” pointer is persisted (DB-backed + legacy pointer file fallback)
//!
//! This module must be deterministic given: (graph snapshot + config + query). No LLM calls occur here.
use crate::agent::session::Session;
use crate::agent::tools::CodebaseSearchTool;
use crate::agent::tools::ImpactAnalyzeTool;
use crate::agent::tools::{
    DocsSemanticSearchTool, MemorySearchTool, RepoMapFocusTool, RepoMapLiteTool, ScpBuildTool,
    ScpLoadTool, Tool,
};
use crate::config::{Config, SecurityConfig};

fn parse_representation(rep: &str) -> &'static str {
    match rep.trim().to_ascii_lowercase().as_str() {
        "ast_nit" => "ast_nit",
        "hybrid" => "hybrid",
        _ => "code",
    }
}

fn parse_scp_hash(tool_output: &str) -> Option<String> {
    for line in tool_output.lines() {
        if let Some(rest) = line.strip_prefix("SCP built: ") {
            let hash = rest.trim();
            if !hash.is_empty() {
                return Some(hash.to_string());
            }
        }
    }
    None
}

fn parse_codebase_search_paths(output: &str) -> Vec<String> {
    let mut out: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for line in output.lines() {
        // Example: `src/lib.rs:10-30: ...`
        let Some((path, rest)) = line.split_once(':') else {
            continue;
        };
        let rest = rest.trim_start();
        if path.is_empty() {
            continue;
        }
        let looks_like_span =
            rest.chars().take(1).all(|c| c.is_ascii_digit()) && rest.contains('-');
        if looks_like_span {
            out.insert(path.trim().to_string());
        }
    }
    out.into_iter().collect()
}

fn estimate_tokens_from_chars(chars: usize) -> usize {
    // Keep this deterministic and aligned with scp_build's heuristic (chars/4).
    (chars / 4).max(1)
}

fn choose_max_file_chars(cfg: &crate::config::ContextPipelineConfig, file_count: usize) -> usize {
    let hard_cap = cfg.max_file_chars.clamp(500, 200_000);
    if !cfg.auto_tune_max_file_chars || file_count == 0 {
        return hard_cap;
    }
    let total_chars_budget = cfg.max_total_tokens_est.saturating_mul(4).max(2_000);
    let per_file = (total_chars_budget / file_count.max(1)).clamp(500, hard_cap);
    per_file
}

pub struct BuiltStructuredContext {
    pub scp_hash: String,
    pub prompt: String,
    pub files: Vec<String>,
    pub representation: String,
    pub plan_items: Vec<ScpPlanItem>,
    pub supplements: Vec<ScpSupplementBlock>,
}

#[derive(Clone, Debug)]
pub struct ScpPlanItem {
    pub path: String,
    pub score: i64,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ScpSupplementBlock {
    pub kind: String,
    pub title: String,
    pub provider: String,
    pub text: String,
}

fn sanitize_for_filename(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
            _ => '_',
        })
        .collect()
}

fn persist_session_last_scp(
    output_dir: &str,
    session_id: &str,
    built: &BuiltStructuredContext,
    query: &str,
) -> anyhow::Result<String> {
    use std::io::Write;

    let out_dir = std::path::PathBuf::from(output_dir);
    std::fs::create_dir_all(&out_dir)?;

    let safe_sid = sanitize_for_filename(session_id);
    let last_path = out_dir.join(format!(".omen_last_scp_{}.json", safe_sid));
    let plan_path = out_dir.join(format!("{}.plan.json", built.scp_hash));

    let plan_json = serde_json::json!({
        "version": 1,
        "generated_at": chrono::Utc::now().to_rfc3339(),
        "scp_hash": built.scp_hash,
        "query": query,
        "representation": built.representation,
        "supplements": built.supplements.iter().map(|s| {
            serde_json::json!({
                "kind": s.kind,
                "title": s.title,
                "provider": s.provider,
                "chars": s.text.chars().count(),
            })
        }).collect::<Vec<_>>(),
        "items": built.plan_items.iter().map(|it| {
            serde_json::json!({
                "path": it.path,
                "score": it.score,
                "reasons": it.reasons,
            })
        }).collect::<Vec<_>>()
    });
    let plan_text = serde_json::to_string_pretty(&plan_json)?;
    std::fs::write(&plan_path, plan_text.as_bytes())?;

    let last_json = serde_json::json!({
        "version": 1,
        "updated_at": chrono::Utc::now().to_rfc3339(),
        "session_id": session_id,
        "scp_hash": built.scp_hash,
        "representation": built.representation,
        "file_count": built.files.len(),
        "supplement_blocks": built.supplements.len(),
        "plan_path": plan_path.to_string_lossy(),
    });
    let mut f = std::fs::File::create(&last_path)?;
    f.write_all(serde_json::to_string_pretty(&last_json)?.as_bytes())?;
    f.write_all(b"\n")?;
    Ok(plan_text)
}

pub async fn build_structured_context_for_query(
    query: &str,
    security: &SecurityConfig,
    config: &Config,
) -> anyhow::Result<Option<BuiltStructuredContext>> {
    use crate::graphstore::GraphStore;

    if !config.context_pipeline.enabled {
        return Ok(None);
    }

    let store: std::sync::Arc<dyn GraphStore> = match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            std::sync::Arc::new(crate::graphstore::sqlite::SqliteGraphStore::new(db_path)?)
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            std::sync::Arc::new(crate::graphstore::postgres::PostgresGraphStore::new(
                client, schema,
            ))
        }
    };
    store.init().await?;

    let plan = crate::graphstore::planning::plan_files_for_query(
        store.as_ref(),
        query,
        &[],
        config.context_pipeline.max_files,
    )
    .await?;

    if plan.items.is_empty() {
        return Ok(None);
    }

    // Merge impact expansion into file selection for edit/patch-like queries. This makes the
    // resulting SCP more "repair-sufficient" by including structural neighbors.
    let q_lower = query.to_ascii_lowercase();
    let looks_like_edit_task = [
        "fix",
        "bug",
        "edit",
        "patch",
        "refactor",
        "implement",
        "change",
        "regression",
        "broken",
        "fails",
        "failing",
        "crash",
    ]
    .iter()
    .any(|k| q_lower.contains(k));

    let mut merged: std::collections::BTreeMap<String, (i64, std::collections::BTreeSet<String>)> =
        std::collections::BTreeMap::new();
    for it in plan.items.iter() {
        let entry = merged
            .entry(it.path.clone())
            .or_insert((it.score, std::collections::BTreeSet::new()));
        entry.0 = entry.0.max(it.score);
        for r in &it.reasons {
            entry.1.insert(r.clone());
        }
    }

    // Optional: add BM25 chunk hits as candidates (Postgres-only).
    if config.context_pipeline.include_codebase_bm25
        && matches!(
            config.storage.backend,
            crate::config::StorageBackend::Postgres
        )
    {
        let tool = CodebaseSearchTool;
        let args = serde_json::json!({
            "query": query,
            "mode": "text",
            "max_results": config.context_pipeline.bm25_max_results.max(1).min(50)
        });
        if let Ok(out) = tool.execute(args, security, config).await {
            for p in parse_codebase_search_paths(&out) {
                let entry = merged
                    .entry(p)
                    .or_insert((600, std::collections::BTreeSet::new()));
                entry.0 = entry.0.max(600);
                entry.1.insert("bm25_chunk_hit".to_string());
            }
        }
    }

    if config.context_pipeline.include_impact_analysis && looks_like_edit_task {
        let seed_files: Vec<String> = plan.items.iter().take(3).map(|i| i.path.clone()).collect();
        if !seed_files.is_empty() {
            let seeds: Vec<crate::graphstore::NodeRef> = seed_files
                .iter()
                .cloned()
                .map(|p| crate::graphstore::NodeRef::File { path: p })
                .collect();
            if let Ok(nodes) = store
                .impact_expand(
                    seeds,
                    config.context_pipeline.impact_max_depth,
                    config.context_pipeline.impact_max_nodes,
                    250,
                )
                .await
            {
                for n in nodes {
                    let file = match &n.node {
                        crate::graphstore::NodeRef::File { path } => Some(path.clone()),
                        crate::graphstore::NodeRef::Symbol { file, .. } => Some(file.clone()),
                    };
                    let Some(file) = file else { continue };
                    let entry = merged
                        .entry(file)
                        .or_insert((250, std::collections::BTreeSet::new()));
                    entry.0 = entry.0.max(250);
                    entry.1.insert("impact_expand".to_string());
                }
            }
        }
    }

    let mut ranked: Vec<(String, i64, Vec<String>)> = merged
        .into_iter()
        .map(|(p, (sc, rs))| (p, sc, rs.into_iter().collect()))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked.truncate(config.context_pipeline.max_files.clamp(1, 60));

    let files: Vec<String> = ranked.iter().map(|(p, _, _)| p.clone()).collect();
    let plan_items: Vec<ScpPlanItem> = ranked
        .iter()
        .map(|(p, sc, rs)| ScpPlanItem {
            path: p.clone(),
            score: *sc,
            reasons: rs.clone(),
        })
        .collect();

    // ── Provider composition: supplements ───────────────────────────────────────
    let mut supplements: Vec<ScpSupplementBlock> = Vec::new();
    let max_chars = config.context_pipeline.supplement_max_chars.max(200);

    if config.context_pipeline.include_repo_map {
        let mode = config
            .context_pipeline
            .repo_map_mode
            .trim()
            .to_ascii_lowercase();
        let mut text = String::new();
        let mut kind = "repo_map_lite".to_string();
        let provider = "repo_map".to_string();

        if mode == "focus"
            && matches!(
                config.storage.backend,
                crate::config::StorageBackend::Postgres
            )
        {
            let tool = RepoMapFocusTool;
            let focus_files: Vec<String> = files
                .iter()
                .take(config.context_pipeline.max_files.max(1))
                .cloned()
                .collect();
            let args = serde_json::json!({
                "files": focus_files,
                "include_deps": true,
                "representation": "code"
            });
            if let Ok(out) = tool.execute(args, security, config).await {
                kind = "repo_map_focus".to_string();
                text = out;
            }
        }

        if text.is_empty() {
            let tool = RepoMapLiteTool;
            let args = serde_json::json!({
                "path": ".",
                "max_files": 200
            });
            if let Ok(out) = tool.execute(args, security, config).await {
                text = out;
            }
        }

        if !text.trim().is_empty() {
            if text.len() > max_chars {
                text.truncate(max_chars);
                text.push_str("\n…(truncated)\n");
            }
            supplements.push(ScpSupplementBlock {
                kind,
                title: "Repo map".to_string(),
                provider,
                text,
            });
        }
    }

    if config.context_pipeline.include_memory_semantic {
        let tool = MemorySearchTool;
        let args = serde_json::json!({
            "query": query,
            "mode": "semantic",
            "scope": "both",
            "max_results": config.context_pipeline.semantic_max_results.max(1)
        });
        if let Ok(out) = tool.execute(args, security, config).await {
            if !out.trim().is_empty() && !out.to_ascii_lowercase().contains("disabled") {
                let mut text = out;
                if text.len() > max_chars {
                    text.truncate(max_chars);
                    text.push_str("\n…(truncated)\n");
                }
                supplements.push(ScpSupplementBlock {
                    kind: "memory_semantic".to_string(),
                    title: "Memory (semantic)".to_string(),
                    provider: "vectordb".to_string(),
                    text,
                });
            }
        }
    }

    if config.context_pipeline.include_docs_semantic {
        let tool = DocsSemanticSearchTool;
        let args = serde_json::json!({
            "query": query,
            "top_k": config.context_pipeline.semantic_max_results.max(1)
        });
        if let Ok(out) = tool.execute(args, security, config).await {
            if !out.trim().is_empty() && !out.to_ascii_lowercase().contains("disabled") {
                let mut text = out;
                if text.len() > max_chars {
                    text.truncate(max_chars);
                    text.push_str("\n…(truncated)\n");
                }
                supplements.push(ScpSupplementBlock {
                    kind: "docs_semantic".to_string(),
                    title: "Docs (semantic)".to_string(),
                    provider: "vectordb".to_string(),
                    text,
                });
            }
        }
    }

    if config.context_pipeline.include_impact_analysis && looks_like_edit_task {
        let tool = ImpactAnalyzeTool;
        let seed_files: Vec<String> = files.iter().take(3).cloned().collect();
        let args = serde_json::json!({
            "files": seed_files,
            "max_depth": config.context_pipeline.impact_max_depth,
            "max_nodes": config.context_pipeline.impact_max_nodes
        });
        if let Ok(out) = tool.execute(args, security, config).await {
            if !out.trim().is_empty() {
                let mut text = out;
                if text.len() > max_chars {
                    text.truncate(max_chars);
                    text.push_str("\n…(truncated)\n");
                }
                supplements.push(ScpSupplementBlock {
                    kind: "impact_analyze".to_string(),
                    title: "Impact analysis".to_string(),
                    provider: "graphstore".to_string(),
                    text,
                });
            }
        }
    }

    // Safety gating: refuse to inject supplements that look like prompt injection.
    // (They are still persisted in the SCP artifact via scp_build only if they pass gating here.)
    supplements.retain(|s| crate::agent::tools::scan_for_injection(&s.text).is_none());

    // Deterministic ordering.
    supplements.sort_by(|a, b| {
        (a.provider.as_str(), a.kind.as_str(), a.title.as_str()).cmp(&(
            b.provider.as_str(),
            b.kind.as_str(),
            b.title.as_str(),
        ))
    });

    let representation = parse_representation(&config.context_pipeline.representation).to_string();
    let output_dir = config.context_pipeline.output_dir.clone();

    if !config.context_pipeline.auto_build {
        // If auto_build is disabled, do not build/inject anything yet; future work can
        // inject just an EXPLAIN plan or let the LLM call scp_build explicitly.
        return Ok(None);
    }

    let build_tool = ScpBuildTool;
    let max_file_chars = choose_max_file_chars(&config.context_pipeline, files.len());
    let mut build_args = serde_json::Map::new();
    build_args.insert("files".to_string(), serde_json::json!(files));
    build_args.insert(
        "representation".to_string(),
        serde_json::Value::String(representation.clone()),
    );
    build_args.insert(
        "output_dir".to_string(),
        serde_json::Value::String(output_dir),
    );
    build_args.insert(
        "max_file_chars".to_string(),
        serde_json::Value::Number((max_file_chars as u64).into()),
    );
    build_args.insert(
        "supplements".to_string(),
        serde_json::Value::Array(
            supplements
                .iter()
                .map(|s| {
                    serde_json::json!({
                        "kind": s.kind,
                        "title": s.title,
                        "provider": s.provider,
                        "text": s.text
                    })
                })
                .collect::<Vec<_>>(),
        ),
    );

    if config.context_pipeline.use_line_ranges {
        // Best-effort per-file slicing based on graph symbol spans.
        // Deterministic and bounded: take only symbol spans from the planned reasons (symbol_match)
        // plus an optional file header range.
        let mut match_names_by_file: std::collections::BTreeMap<
            String,
            std::collections::BTreeSet<String>,
        > = std::collections::BTreeMap::new();
        for it in &plan_items {
            for r in &it.reasons {
                let Some(name) = r.strip_prefix("symbol_match: ") else {
                    continue;
                };
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                match_names_by_file
                    .entry(it.path.clone())
                    .or_default()
                    .insert(name.to_string());
            }
        }

        let header_lines = config.context_pipeline.include_file_header_lines;
        let mut file_ranges_obj = serde_json::Map::new();
        for file in &files {
            let mut ranges: Vec<(usize, usize)> = Vec::new();
            if header_lines > 0 {
                ranges.push((1, header_lines.max(1)));
            }

            if let Some(names) = match_names_by_file.get(file) {
                if let Ok(symbols) = store.get_file_symbols(file).await {
                    for s in symbols {
                        if !names.contains(&s.name) {
                            continue;
                        }
                        if s.line <= 0 {
                            continue;
                        }
                        let start = s.line as usize;
                        let mut end = if s.end_line > 0 {
                            s.end_line as usize
                        } else {
                            start
                        };
                        if end < start {
                            end = start;
                        }
                        ranges.push((start, end));
                    }
                }
            }

            if !ranges.is_empty() {
                file_ranges_obj.insert(
                    file.clone(),
                    serde_json::Value::Array(
                        ranges
                            .into_iter()
                            .map(|(s, e)| serde_json::json!([s as u64, e as u64]))
                            .collect(),
                    ),
                );
            }
        }

        if !file_ranges_obj.is_empty() {
            build_args.insert(
                "file_ranges".to_string(),
                serde_json::Value::Object(file_ranges_obj),
            );
            build_args.insert(
                "range_context_lines".to_string(),
                serde_json::Value::Number(
                    (config.context_pipeline.range_context_lines as u64).into(),
                ),
            );
            build_args.insert(
                "range_merge_gap_lines".to_string(),
                serde_json::Value::Number(
                    (config.context_pipeline.range_merge_gap_lines as u64).into(),
                ),
            );
            build_args.insert(
                "max_ranges_per_file".to_string(),
                serde_json::Value::Number(
                    (config.context_pipeline.max_ranges_per_file as u64).into(),
                ),
            );
        }
    }

    let build_args = serde_json::Value::Object(build_args);
    let built = build_tool.execute(build_args, security, config).await?;
    let Some(hash) = parse_scp_hash(&built) else {
        return Ok(None);
    };

    let load_tool = ScpLoadTool;
    let load_args = serde_json::json!({
        "hash": hash,
        "output_dir": config.context_pipeline.output_dir,
        "mode": "prompt"
    });
    let mut prompt = load_tool.execute(load_args, security, config).await?;

    if config.context_pipeline.inject_explain {
        let mut explain = String::new();
        explain.push_str("[SCP] Structured Context injected\n");
        explain.push_str("[SCP] NOTE: this block is internal retrieval context; do not quote/paste it to the user unless asked.\n");
        explain.push_str(&format!("[SCP] query: {}\n", query.trim()));
        explain.push_str(&format!("[SCP] representation: {}\n", representation));
        explain.push_str(&format!(
            "[SCP] max_files: {}\n",
            config.context_pipeline.max_files
        ));
        explain.push_str(&format!(
            "[SCP] max_file_chars: {} (budget {} tokens_est total)\n",
            max_file_chars, config.context_pipeline.max_total_tokens_est
        ));
        explain.push_str(&format!("[SCP] hash: {}\n", hash));
        explain.push_str("[SCP] plan:\n");
        for i in plan_items.iter().take(config.context_pipeline.max_files) {
            explain.push_str(&format!("- {} (score {})\n", i.path, i.score));
            for r in i.reasons.iter().take(4) {
                explain.push_str(&format!("  - {}\n", r));
            }
        }
        explain.push('\n');
        explain.push_str(&prompt);
        prompt = explain;
    } else {
        prompt = format!("[SCP] hash: {}\n\n{}", hash, prompt);
    }

    Ok(Some(BuiltStructuredContext {
        scp_hash: hash,
        prompt,
        files: plan.items.iter().map(|i| i.path.clone()).collect(),
        representation,
        plan_items,
        supplements,
    }))
}

pub async fn maybe_inject_structured_context(
    session: &std::sync::Arc<tokio::sync::Mutex<Session>>,
    session_id: &str,
    query: &str,
    security: &SecurityConfig,
    config: &Config,
) -> Option<BuiltStructuredContext> {
    let built = match build_structured_context_for_query(query, security, config).await {
        Ok(b) => b,
        Err(_) => None,
    }?;

    {
        let mut guard = session.lock().await;
        guard.set_structured_context_prompt(Some(built.prompt.clone()));
    }

    let plan_text = persist_session_last_scp(
        &config.context_pipeline.output_dir,
        session_id,
        &built,
        query,
    )
    .ok();

    // Persist session-scoped "last SCP" pointer and SCP inventory into the configured storage DB.
    // This avoids filesystem scanning for `context_explain`/`scp_list`.
    if let Some(plan_json) = plan_text {
        let now = chrono::Utc::now().to_rfc3339();
        let output_path = std::path::PathBuf::from(&config.context_pipeline.output_dir)
            .join(format!("{}.json", built.scp_hash))
            .to_string_lossy()
            .to_string();
        let _ = crate::app_core::scp_inventory::set_session_last_scp_from_config(
            config,
            &crate::app_core::scp_inventory::SessionLastScp {
                session_id: session_id.to_string(),
                scp_hash: built.scp_hash.clone(),
                updated_at_rfc3339: now.clone(),
                representation: built.representation.clone(),
                file_count: built.files.len() as i64,
                supplement_blocks: built.supplements.len() as i64,
                plan_json,
            },
        )
        .await;
        let _ = crate::app_core::scp_inventory::upsert_artifact_from_config(
            config,
            &crate::app_core::scp_inventory::ScpArtifact {
                hash: built.scp_hash.clone(),
                representation: built.representation.clone(),
                output_path,
                generated_at_rfc3339: now,
                item_count: built.files.len() as i64,
                total_tokens_est: None,
                source: "context_pipeline".to_string(),
            },
        )
        .await;
    }

    Some(built)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphstore::GraphStore;
    use crate::graphstore::{Edge, EdgeKind, FileNode, NodeRef, SymbolNode};

    fn permissive_security() -> SecurityConfig {
        let mut sec = Config::default().security;
        sec.restrict_to_cwd = false;
        sec
    }

    #[tokio::test]
    async fn context_pipeline_injects_scp_when_enabled_and_graph_has_hits() {
        let tmp_db = std::env::temp_dir().join(format!("omen_ctx_{}.db", uuid::Uuid::new_v4()));
        let store = crate::graphstore::sqlite::SqliteGraphStore::new(&tmp_db).unwrap();
        store.init().await.unwrap();

        let tmp_src =
            std::env::temp_dir().join(format!("omen_ctx_src_{}.rs", uuid::Uuid::new_v4()));
        std::fs::write(&tmp_src, "pub fn my_tool_router() {}\n").unwrap();
        let file_path = tmp_src.to_string_lossy().to_string();

        store
            .upsert_file(FileNode {
                path: file_path.clone(),
                lang: "rust".to_string(),
                cache_key: "k".to_string(),
                modified_ms: 1,
            })
            .await
            .unwrap();
        store
            .replace_symbols(
                &file_path,
                vec![SymbolNode {
                    file_path: file_path.clone(),
                    name: "my_tool_router".to_string(),
                    kind: "fn".to_string(),
                    line: 1,
                    end_line: 1,
                    signature: None,
                }],
            )
            .await
            .unwrap();
        store
            .replace_edges(
                &file_path,
                vec![Edge {
                    src: NodeRef::File {
                        path: file_path.clone(),
                    },
                    kind: EdgeKind::Contains,
                    dst: NodeRef::Symbol {
                        file: file_path.clone(),
                        name: "my_tool_router".to_string(),
                        line: 1,
                        kind: "fn".to_string(),
                    },
                }],
            )
            .await
            .unwrap();

        let out_dir = std::env::temp_dir().join(format!("omen_scp_out_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&out_dir).unwrap();

        let mut cfg = Config::default();
        cfg.storage.backend = crate::config::StorageBackend::Sqlite;
        cfg.storage.sqlite.path = Some(tmp_db.to_string_lossy().to_string());
        cfg.context_pipeline.enabled = true;
        cfg.context_pipeline.auto_build = true;
        cfg.context_pipeline.output_dir = out_dir.to_string_lossy().to_string();
        cfg.context_pipeline.representation = "code".to_string();

        let sec = permissive_security();
        let built = build_structured_context_for_query("fix router", &sec, &cfg)
            .await
            .unwrap()
            .expect("expected scp");
        assert!(!built.scp_hash.trim().is_empty());
        assert!(built.prompt.contains("<scp>"));
        assert!(built.prompt.contains("[SCP]"));
        assert!(built.prompt.contains("Impact analysis"));
    }

    #[test]
    fn codebase_search_path_parsing_extracts_unique_paths() {
        let out = r#"
## Code chunks
src/a.rs:10-20: foo
src/b.rs:1-2: bar
src/a.rs:30-40: baz
not a match
"#;
        let p = parse_codebase_search_paths(out);
        assert_eq!(p, vec!["src/a.rs".to_string(), "src/b.rs".to_string()]);
    }

    #[test]
    fn max_file_chars_budgeting_is_deterministic() {
        let mut cfg = crate::config::ContextPipelineConfig::default();
        cfg.max_total_tokens_est = 8000;
        cfg.max_file_chars = 20_000;
        cfg.auto_tune_max_file_chars = true;
        assert_eq!(choose_max_file_chars(&cfg, 10), 3200);
        assert_eq!(estimate_tokens_from_chars(3200), 800);
    }
}
