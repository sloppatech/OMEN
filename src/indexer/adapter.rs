use crate::app_core::interfaces::{DomainError, Indexer};
#[allow(dead_code)]
use async_trait::async_trait;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;

struct IndexData {
    files: HashMap<String, String>,
    symbols: HashMap<String, Vec<String>>,
    repo_map: String,
    indexed: bool,
}

pub struct IndexerAdapter {
    root: PathBuf,
    data: Arc<Mutex<IndexData>>,
}

impl IndexerAdapter {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            data: Arc::new(Mutex::new(IndexData {
                files: HashMap::new(),
                symbols: HashMap::new(),
                repo_map: String::new(),
                indexed: false,
            })),
        }
    }

    fn scan_directory(&self, dir: &Path, data: &mut IndexData) -> Result<(), DomainError> {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if name == ".git"
                        || name == "target"
                        || name == "node_modules"
                        || name == ".next"
                    {
                        continue;
                    }
                    self.scan_directory(&path, data)?;
                } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if matches!(
                        ext,
                        "rs" | "ts"
                            | "tsx"
                            | "js"
                            | "jsx"
                            | "py"
                            | "go"
                            | "c"
                            | "cpp"
                            | "h"
                            | "hpp"
                    ) {
                        if let Ok(content) = std::fs::read_to_string(&path) {
                            let _cache_key = compute_cache_key(&content);
                            let rel_path = path
                                .strip_prefix(&self.root)
                                .unwrap_or(&path)
                                .to_string_lossy()
                                .to_string();
                            data.files.insert(rel_path.clone(), content.clone());
                            self.extract_symbols(&rel_path, &content, data);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn extract_symbols(&self, path: &str, content: &str, data: &mut IndexData) {
        for (line_num, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("pub fn ")
                || trimmed.starts_with("pub async fn ")
                || trimmed.starts_with("fn ")
                || trimmed.starts_with("async fn ")
            {
                let name = trimmed
                    .split_whitespace()
                    .skip(1)
                    .next()
                    .map(|n| n.trim_end_matches('(').to_string());
                if let Some(name) = name {
                    data.symbols.entry(name.clone()).or_default().push(format!(
                        "{}:{}:{}",
                        path,
                        line_num + 1,
                        name
                    ));
                }
            }
            if trimmed.starts_with("pub struct ")
                || trimmed.starts_with("struct ")
                || trimmed.starts_with("pub trait ")
                || trimmed.starts_with("trait ")
                || trimmed.starts_with("pub enum ")
                || trimmed.starts_with("enum ")
            {
                let kind = if trimmed.contains("struct") {
                    "struct"
                } else if trimmed.contains("trait") {
                    "trait"
                } else {
                    "enum"
                };
                let name = trimmed
                    .split_whitespace()
                    .skip(1)
                    .next()
                    .map(|n| n.to_string());
                if let Some(name) = name {
                    data.symbols.entry(name.clone()).or_default().push(format!(
                        "{}:{}:{} ({})",
                        path,
                        line_num + 1,
                        name,
                        kind
                    ));
                }
            }
        }
    }

    fn build_repo_map(&self, data: &IndexData) -> String {
        let mut map = String::new();
        let mut files_by_dir: HashMap<String, Vec<String>> = HashMap::new();
        for path in data.files.keys() {
            let dir = Path::new(path)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let file = Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            files_by_dir.entry(dir).or_default().push(file);
        }

        for (dir, mut files) in files_by_dir {
            if !dir.is_empty() {
                map.push_str(&format!("\n{}/\n", dir));
            }
            files.sort();
            for file in &files {
                map.push_str(&format!("  {}\n", file));
            }
        }

        if !data.symbols.is_empty() {
            map.push_str("\n--- Symbols ---\n");
            let mut symbols: Vec<_> = data.symbols.iter().collect();
            symbols.sort_by_key(|(name, _)| name.to_lowercase());
            for (name, locations) in symbols.iter().take(200) {
                map.push_str(&format!("{}: {}\n", name, locations.join(", ")));
            }
        }

        map
    }
}

fn compute_cache_key(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

#[async_trait]
impl Indexer for IndexerAdapter {
    async fn index_codebase(&self) -> Result<(), DomainError> {
        let mut data = self.data.lock().await;
        data.files.clear();
        data.symbols.clear();
        if let Err(e) = self.scan_directory(&self.root, &mut data) {
            data.indexed = false;
            return Err(e);
        }
        data.repo_map = self.build_repo_map(&data);
        data.indexed = true;
        Ok(())
    }

    async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError> {
        let data = self.data.lock().await;
        if !data.indexed {
            return Err(DomainError::Fatal(
                "Index not built. Call index_codebase first.".to_string(),
            ));
        }

        let query_lower = query.to_lowercase();
        let mut results = Vec::new();

        for (path, content) in &data.files {
            if content.to_lowercase().contains(&query_lower) {
                let lines: Vec<_> = content
                    .lines()
                    .enumerate()
                    .filter(|(_, line)| line.to_lowercase().contains(&query_lower))
                    .map(|(num, line)| format!("{}:{}: {}", path, num + 1, line.trim()))
                    .collect();
                results.extend(lines);
                if results.len() >= limit {
                    break;
                }
            }
        }

        results.truncate(limit);
        Ok(results)
    }

    async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError> {
        let data = self.data.lock().await;
        if !data.indexed {
            return Err(DomainError::Fatal(
                "Index not built. Call index_codebase first.".to_string(),
            ));
        }

        let exact = data.symbols.get(name).cloned().unwrap_or_default();
        if !exact.is_empty() {
            return Ok(exact);
        }

        let partial: Vec<_> = data
            .symbols
            .iter()
            .filter(|(k, _)| k.to_lowercase().contains(&name.to_lowercase()))
            .flat_map(|(_, v)| v.clone())
            .collect();
        Ok(partial)
    }

    async fn generate_repo_map(&self) -> Result<String, DomainError> {
        let data = self.data.lock().await;
        if !data.indexed {
            return Err(DomainError::Fatal(
                "Index not built. Call index_codebase first.".to_string(),
            ));
        }
        Ok(data.repo_map.clone())
    }

    fn is_indexed(&self) -> bool {
        self.data.try_lock().map(|g| g.indexed).unwrap_or(false)
    }
}
