use crate::app_core::interfaces::{DomainError, Indexer};
use crate::indexer::codebase::{compute_cache_key, CodebaseIndexer, IndexState, PathAndCacheKey};
#[allow(dead_code)]
use async_trait::async_trait;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio_postgres::{Client, NoTls};

pub struct PostgresIndexer {
    client: Arc<Client>,
    schema: String,
    artifact_id: String,
    state: Arc<std::sync::Mutex<Option<IndexState>>>,
}

impl PostgresIndexer {
    pub async fn connect(url: &str, schema: &str, artifact_id: &str) -> Result<Self, DomainError> {
        let (client, connection) = tokio_postgres::connect(url, NoTls)
            .await
            .map_err(|e| DomainError::ConnectionFailed(e.to_string()))?;

        tokio::spawn(async move {
            let _ = connection.await;
        });

        let client = Arc::new(client);
        let indexer = CodebaseIndexer::new(schema.to_string(), artifact_id.to_string());
        indexer
            .init_tables(&client)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        let state = IndexState::load(&client, schema, artifact_id)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        Ok(Self {
            client,
            schema: schema.to_string(),
            artifact_id: artifact_id.to_string(),
            state: Arc::new(std::sync::Mutex::new(Some(state))),
        })
    }

    pub fn client(&self) -> Arc<Client> {
        self.client.clone()
    }

    fn scan_files(&self, dir: &Path, files: &mut HashMap<String, PathAndCacheKey>) {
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
                    self.scan_files(&path, files);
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
                            let cache_key = compute_cache_key(&content);
                            let rel_path = path.to_string_lossy().to_string();
                            files.insert(
                                rel_path.clone(),
                                PathAndCacheKey {
                                    path: rel_path,
                                    cache_key,
                                },
                            );
                        }
                    }
                }
            }
        }
    }
}

#[async_trait]
impl Indexer for PostgresIndexer {
    async fn index_codebase(&self) -> Result<(), DomainError> {
        let indexer = CodebaseIndexer::new(self.schema.clone(), self.artifact_id.clone());

        let mut current_files = HashMap::new();
        let cwd = std::env::current_dir().map_err(|e| DomainError::Fatal(e.to_string()))?;
        self.scan_files(&cwd, &mut current_files);

        let results = indexer
            .refresh(&self.client, current_files.clone())
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        for item in &results.compute {
            if let Err(e) = indexer.delete_file(&self.client, &item.path).await {
                eprintln!("Index delete_file error for {}: {}", item.path, e);
            }
        }

        for item in &results.add_tag {
            if let Err(e) = indexer
                .add_tag(&self.client, &item.path, &item.cache_key)
                .await
            {
                eprintln!("Index add_tag error for {}: {}", item.path, e);
            }
        }

        for item in &results.del {
            if let Err(e) = indexer.remove_tag(&self.client, &item.path).await {
                eprintln!("Index remove_tag error for {}: {}", item.path, e);
            }
        }

        let state = IndexState::load(&self.client, &self.schema, &self.artifact_id)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        let mut guard = self.state.lock().unwrap();
        *guard = Some(state);
        Ok(())
    }

    async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError> {
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT path, line_number, content FROM \"{}\".code_chunks \
                     WHERE to_tsvector('simple', content) @@ plainto_tsquery('simple', $1) \
                     AND artifact_id = $2 \
                     ORDER BY ts_rank(to_tsvector('simple', content), plainto_tsquery('simple', $1)) DESC \
                     LIMIT $3",
                    self.schema
                ),
                &[&query, &self.artifact_id, &(limit as i64)],
            )
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let path: String = r.get(0);
                let line: i64 = r.get(1);
                let content: String = r.get(2);
                format!("{}:{}: {}", path, line, content)
            })
            .collect())
    }

    async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError> {
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT path, line_number, symbol_name, symbol_kind FROM \"{}\".symbols \
                     WHERE symbol_name ILIKE $1 AND artifact_id = $2 \
                     ORDER BY line_number ASC \
                     LIMIT 50",
                    self.schema
                ),
                &[&format!("%{}%", name), &self.artifact_id],
            )
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let path: String = r.get(0);
                let line: i64 = r.get(1);
                let sym_name: String = r.get(2);
                let kind: String = r.get(3);
                format!("{}:{}:{} ({})", path, line, sym_name, kind)
            })
            .collect())
    }

    async fn generate_repo_map(&self) -> Result<String, DomainError> {
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT DISTINCT path FROM \"{}\".code_chunks WHERE artifact_id = $1 ORDER BY path",
                    self.schema
                ),
                &[&self.artifact_id],
            )
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        let mut map = String::new();
        for row in rows {
            let path: String = row.get(0);
            map.push_str(&format!("{}\n", path));
        }
        Ok(map)
    }

    fn is_indexed(&self) -> bool {
        self.state.lock().unwrap().is_some()
    }
}
