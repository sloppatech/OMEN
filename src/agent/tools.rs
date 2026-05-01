use anyhow::Result;
use async_trait::async_trait;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio_postgres::NoTls;

use crate::agent::plan::{Plan, SharedPlan};
use crate::config::{Config, SecurityConfig};

pub use crate::agent::tool_safety::{sanitize_surrogates, scan_for_injection};

mod registry;
pub mod greenfield;
pub use registry::ToolRegistry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodeRepresentation {
    Code,
    AstNit,
    Hybrid,
}

fn parse_representation(args: &serde_json::Value) -> CodeRepresentation {
    match args
        .get("representation")
        .and_then(|v| v.as_str())
        .unwrap_or("code")
        .to_ascii_lowercase()
        .as_str()
    {
        "ast_nit" | "astnit" | "ast(nit)" => CodeRepresentation::AstNit,
        "hybrid" => CodeRepresentation::Hybrid,
        _ => CodeRepresentation::Code,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileViewMode {
    Raw,
    Map,
    Focus,
    Delta,
    Hybrid,
}

fn parse_file_view_mode(args: &serde_json::Value) -> FileViewMode {
    match args
        .get("view")
        .and_then(|v| v.as_str())
        .unwrap_or("raw")
        .to_ascii_lowercase()
        .as_str()
    {
        "map" => FileViewMode::Map,
        "focus" => FileViewMode::Focus,
        "delta" => FileViewMode::Delta,
        "hybrid" => FileViewMode::Hybrid,
        _ => FileViewMode::Raw,
    }
}

fn generate_file_map(path_str: &str, content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let total = lines.len();
    let ext = Path::new(path_str)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    let mut out = format!("File map: {}\nLines: {}\n", path_str, total);

    if matches!(
        ext,
        "rs" | "go" | "py" | "ts" | "tsx" | "js" | "jsx" | "java" | "c" | "cpp" | "h"
    ) {
        out.push_str(&extract_structural_symbols(&lines, ext));
    } else {
        if total > 0 {
            let preview_end = total.min(10);
            out.push_str(&format!("\n--- first {} lines ---\n", preview_end));
            for line in &lines[..preview_end] {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

fn extract_structural_symbols(lines: &[&str], ext: &str) -> String {
    let mut sections: Vec<(usize, String)> = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let lnum = i + 1;

        let symbol = match ext {
            "rs" => extract_rust_symbol(trimmed),
            "go" => extract_go_symbol(trimmed),
            "py" => extract_python_symbol(trimmed),
            _ => extract_generic_symbol(trimmed),
        };

        if let Some(s) = symbol {
            sections.push((lnum, s));
        }
    }

    if sections.is_empty() {
        return "\n(no structural symbols found)\n".to_string();
    }

    let mut out = String::from("\nSymbols:\n");
    for (lnum, sym) in &sections {
        out.push_str(&format!("  L{:>4}  {}\n", lnum, sym));
    }
    out
}

fn extract_rust_symbol(line: &str) -> Option<String> {
    let prefixes = [
        "pub fn ",
        "pub async fn ",
        "async fn ",
        "fn ",
        "pub struct ",
        "struct ",
        "pub enum ",
        "enum ",
        "pub trait ",
        "trait ",
        "pub type ",
        "type ",
        "pub const ",
        "const ",
        "pub static ",
        "static ",
        "impl ",
        "pub mod ",
        "mod ",
        "use ",
        "#[",
    ];
    for p in &prefixes {
        if line.starts_with(p) {
            let trimmed = line.trim_end_matches('{').trim_end();
            return Some(trimmed.to_string());
        }
    }
    None
}

fn extract_go_symbol(line: &str) -> Option<String> {
    let prefixes = ["func ", "type ", "var ", "const ", "import "];
    for p in &prefixes {
        if line.starts_with(p) {
            return Some(line.trim_end_matches('{').trim_end().to_string());
        }
    }
    None
}

fn extract_python_symbol(line: &str) -> Option<String> {
    if line.starts_with("def ")
        || line.starts_with("async def ")
        || line.starts_with("class ")
        || line.starts_with("import ")
        || line.starts_with("from ")
    {
        return Some(line.trim_end_matches(':').to_string());
    }
    None
}

fn extract_generic_symbol(line: &str) -> Option<String> {
    if line.len() > 3 && !line.starts_with("//") && !line.starts_with('#') && !line.starts_with('*')
    {
        let has_def = line.contains("function ")
            || line.contains("class ")
            || line.contains("def ")
            || line.contains("=> {");
        if has_def {
            return Some(line.trim_end_matches('{').trim_end().to_string());
        }
    }
    None
}

fn generate_file_focus(path_str: &str, content: &str, query: &str, radius: usize) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let total = lines.len();
    let q = query.to_ascii_lowercase();

    let matches: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.to_ascii_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect();

    if matches.is_empty() {
        return format!("File focus: {}\nNo matches for {:?}\n", path_str, query);
    }

    let mut out = format!(
        "File focus: {} — query {:?} ({} match(es))\n",
        path_str,
        query,
        matches.len()
    );

    let mut printed_up_to = 0usize;
    for &m in &matches {
        let start = m.saturating_sub(radius);
        let end = (m + radius + 1).min(total);
        if start < printed_up_to && printed_up_to > 0 {
            // merge overlapping regions
            let end_real = end.max(printed_up_to);
            for i in printed_up_to..end_real {
                out.push_str(&format!("{:>5} | {}\n", i + 1, lines[i]));
            }
            printed_up_to = end_real;
        } else {
            if printed_up_to > 0 {
                out.push_str("       ⋮\n");
            }
            for i in start..end {
                let marker = if i == m { ">>>" } else { "   " };
                out.push_str(&format!("{:>5}{} {}\n", i + 1, marker, lines[i]));
            }
            printed_up_to = end;
        }
    }
    out
}

#[cfg(test)]
#[path = "tools_tests/mod.rs"]
mod tools_tests;

#[derive(Deserialize, Debug, Clone, Serialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
    pub id: String,
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> serde_json::Value;
    async fn execute(
        &self,
        args: serde_json::Value,
        security: &SecurityConfig,
        config: &Config,
    ) -> Result<String>;
}

fn validate_path(path_str: &str, security: &SecurityConfig) -> Result<PathBuf> {
    let path = Path::new(path_str);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };

    let normalized = normalize_absolute_path(&absolute)?;
    let canonical = match normalized.canonicalize() {
        Ok(p) => p,
        Err(_) => {
            let mut probe = normalized.clone();
            let mut missing = Vec::new();
            while !probe.exists() {
                let Some(name) = probe.file_name().map(|n| n.to_os_string()) else {
                    return Err(anyhow::anyhow!(
                        "Path does not have an existing ancestor: {}",
                        path_str
                    ));
                };
                missing.push(name);
                if !probe.pop() {
                    return Err(anyhow::anyhow!(
                        "Path does not have an existing ancestor: {}",
                        path_str
                    ));
                }
            }
            let mut resolved = probe.canonicalize()?;
            for component in missing.iter().rev() {
                resolved.push(component);
            }
            resolved
        }
    };

    if security.restrict_to_cwd {
        let cwd = std::env::current_dir()?.canonicalize()?;
        if !canonical.starts_with(&cwd) {
            return Err(anyhow::anyhow!(
                "Access denied: Path outside of current working directory."
            ));
        }
    }

    Ok(canonical)
}

fn normalize_absolute_path(path: &Path) -> Result<PathBuf> {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            std::path::Component::RootDir => out.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::Normal(part) => out.push(part),
            std::path::Component::ParentDir => {
                if !out.pop() {
                    return Err(anyhow::anyhow!(
                        "Path escapes filesystem root: {}",
                        path.display()
                    ));
                }
            }
        }
    }
    Ok(out)
}

#[derive(Default)]
struct WebSearchState {
    last_request: Option<Instant>,
    cooldown_until: Option<Instant>,
    backoff_ms: u64,
    cache: HashMap<String, (Instant, String)>,
}

static WEB_SEARCH_STATE: OnceLock<Mutex<WebSearchState>> = OnceLock::new();

fn append_error_log(line: &str) {
    use std::io::Write;
    let ts = chrono::Utc::now().to_rfc3339();
    let payload = format!("[{}] {}\n", ts, line);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("error.log")
    {
        let _ = f.write_all(payload.as_bytes());
    }
}

pub(crate) async fn pg_connect(config: &Config) -> Result<(tokio_postgres::Client, String)> {
    let url = config.storage.postgres.url.as_deref().ok_or_else(|| {
        anyhow::anyhow!("storage.postgres.url is required for postgres-backed tools")
    })?;
    let schema = config.storage.postgres.schema.clone();
    let timeout_ms = config.storage.postgres.connect_timeout_ms;

    let (client, connection) = tokio::time::timeout(
        std::time::Duration::from_millis(timeout_ms),
        tokio_postgres::connect(url, NoTls),
    )
    .await
    .map_err(|_| anyhow::anyhow!("Postgres connect timeout after {}ms", timeout_ms))??;

    tokio::spawn(async move {
        let _ = connection.await;
    });

    Ok((client, schema))
}

/// Tracks file reads per agent turn for dedup, loop prevention, and staleness detection.
#[derive(Debug, Default)]
pub struct ReadTracker {
    read_counts: HashMap<String, usize>,
    last_read_hashes: HashMap<String, String>,
}

impl ReadTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Check a file read. Returns the appropriate result based on dedup/staleness state.
    /// Call this *after* reading the file content but *before* returning it.
    pub fn check_read(&mut self, path: &str, content: &str) -> ReadResult {
        let hash = compute_hash(content);
        let count = self.read_counts.entry(path.to_string()).or_insert(0);
        *count += 1;

        // Check if content changed since last read
        let prev_hash = self.last_read_hashes.get(path);
        let content_changed = prev_hash.map_or(true, |h| h != &hash);

        if *count >= 4 && !content_changed {
            ReadResult::Blocked(*count)
        } else if !content_changed && *count > 1 {
            ReadResult::Cached(*count)
        } else {
            self.last_read_hashes.insert(path.to_string(), hash);
            ReadResult::Fresh
        }
    }

    /// Record a file's hash after a write (so subsequent reads know it changed).
    pub fn record_write(&mut self, path: &str, content: &str) {
        let hash = compute_hash(content);
        self.last_read_hashes.insert(path.to_string(), hash);
        // Reset read count since the file changed
        self.read_counts.remove(path);
    }

    /// Check if a file was modified externally since the agent last read it.
    /// Returns a warning message if stale, None if fresh or never read.
    pub fn check_stale(&self, path: &str, current_content: &str) -> Option<String> {
        let prev_hash = self.last_read_hashes.get(path)?;
        let current_hash = compute_hash(current_content);
        if prev_hash != &current_hash {
            Some(format!(
                "WARNING: {} was modified externally since you last read it. Your view may be stale.\n\n",
                path
            ))
        } else {
            None
        }
    }

    /// Clear state at the start of a new agent turn.
    pub fn reset_turn(&mut self) {
        self.read_counts.clear();
        // Keep last_read_hashes — staleness detection spans turns
    }
}

#[derive(Debug)]
pub enum ReadResult {
    Fresh,
    Cached(usize),
    Blocked(usize),
}

fn compute_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

// ── Tool implementations (split per file; included for surgical edits) ───────

include!("tools/fs/read_file.rs");
include!("tools/fs/write_file.rs");
include!("tools/fs/append_file.rs");
include!("tools/fs/search_replace.rs");
include!("tools/fs/ls.rs");

include!("tools/shell/execute_command.rs");

include!("tools/web/web_search.rs");
include!("tools/web/read_url.rs");

include!("tools/repo/grep_files.rs");
include!("tools/repo/codebase_search.rs");
include!("tools/repo/codebase_search_symbol.rs");
include!("tools/repo/file_diff.rs");
include!("tools/repo/git_status.rs");
include!("tools/repo/git_diff.rs");
include!("tools/repo/git_log.rs");

include!("tools/docs/docs_search.rs");
include!("tools/docs/docs_semantic_search.rs");
include!("tools/docs/docs_list_ingested.rs");
include!("tools/docs/docs_ingest_rustdoc_json.rs");
include!("tools/docs/docs_ingest_directory.rs");
include!("tools/docs/document_codebase_support.rs");
include!("tools/docs/document_codebase.rs");

include!("tools/memory/memory_add.rs");
include!("tools/memory/memory_search.rs");
include!("tools/memory/memory_delete.rs");
include!("tools/memory/memory_update.rs");

include!("tools/index/context_status.rs");
include!("tools/index/codebase_index.rs");
include!("tools/index/repo_map.rs");
include!("tools/index/index_status.rs");
include!("tools/index/repo_map_lite.rs");
include!("tools/index/repo_map_focus.rs");
include!("tools/index/graph_index.rs");
include!("tools/index/scp_build.rs");
include!("tools/index/scp_load.rs");
include!("tools/index/scp_list.rs");
include!("tools/index/scp_plan.rs");
include!("tools/index/context_explain.rs");
include!("tools/index/ast_nit_serialize.rs");
include!("tools/index/ast_nist_serialize.rs");
include!("tools/index/impact_analyze.rs");

include!("tools/research/deep_research.rs");

include!("tools/plan/create_plan.rs");
include!("tools/plan/advance_plan.rs");

include!("tools/plugins/script_tool.rs");

include!("tools/selfmod/selfmod_plan.rs");
include!("tools/selfmod/selfmod_apply.rs");
include!("tools/selfmod/selfmod_cleanup.rs");

/// Returns the LlmConfig for worker (sub-task) LLM calls.
/// Uses the first configured aux host (with its own model) if available; falls back to primary.
fn worker_llm_config(config: &Config) -> crate::config::LlmConfig {
    if let Some(aux) = config.llm.aux_hosts.first() {
        let mut c = config.llm.clone();
        c.host = aux.host.clone();
        c.port = aux.port;
        c.model = aux.model.clone();
        c
    } else {
        config.llm.clone()
    }
}
