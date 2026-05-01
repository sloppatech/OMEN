#[allow(dead_code)]
use anyhow::Result;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use tokio_postgres::Client;

#[derive(Debug, Clone)]
pub struct PathAndCacheKey {
    pub path: String,
    pub cache_key: String,
}

#[derive(Debug, Clone)]
pub struct RefreshIndexResults {
    pub compute: Vec<PathAndCacheKey>,
    pub del: Vec<PathAndCacheKey>,
    pub add_tag: Vec<PathAndCacheKey>,
    pub remove_tag: Vec<PathAndCacheKey>,
}

pub struct IndexState {
    pub tag_catalog: HashMap<String, PathAndCacheKey>,
    pub global_cache: HashMap<String, PathAndCacheKey>,
}

impl IndexState {
    pub async fn load(client: &Client, schema: &str, artifact_id: &str) -> Result<Self> {
        let rows = client
            .query(
                &format!(
                    "SELECT path, cache_key FROM \"{}\".index_catalog WHERE artifact_id = $1",
                    schema
                ),
                &[&artifact_id],
            )
            .await?;

        let mut tag_catalog = HashMap::new();
        for row in rows {
            let path: String = row.get(0);
            let cache_key: String = row.get(1);
            tag_catalog.insert(path.clone(), PathAndCacheKey { path, cache_key });
        }

        let rows = client
            .query(
                &format!(
                    "SELECT cache_key, path FROM \"{}\".global_cache WHERE artifact_id = $1",
                    schema
                ),
                &[&artifact_id],
            )
            .await?;

        let mut global_cache = HashMap::new();
        for row in rows {
            let cache_key: String = row.get(0);
            let path: String = row.get(1);
            global_cache.insert(cache_key.clone(), PathAndCacheKey { path, cache_key });
        }

        Ok(Self {
            tag_catalog,
            global_cache,
        })
    }

    pub fn compute_diff(
        &self,
        current_files: &HashMap<String, PathAndCacheKey>,
    ) -> RefreshIndexResults {
        let mut compute = Vec::new();
        let mut del = Vec::new();
        let mut add_tag = Vec::new();
        let mut remove_tag = Vec::new();

        for (path, current) in current_files {
            if let Some(cataloged) = self.tag_catalog.get(path) {
                if current.cache_key != cataloged.cache_key {
                    if self.global_cache.contains_key(&current.cache_key) {
                        add_tag.push(current.clone());
                    } else {
                        compute.push(current.clone());
                    }
                }
            } else {
                if self.global_cache.contains_key(&current.cache_key) {
                    add_tag.push(current.clone());
                } else {
                    compute.push(current.clone());
                }
            }
        }

        for (path, cataloged) in &self.tag_catalog {
            if !current_files.contains_key(path) {
                del.push(cataloged.clone());
                remove_tag.push(cataloged.clone());
            }
        }

        RefreshIndexResults {
            compute,
            del,
            add_tag,
            remove_tag,
        }
    }
}

pub fn compute_cache_key(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub struct CodebaseIndexer {
    schema: String,
    artifact_id: String,
}

impl CodebaseIndexer {
    pub fn new(schema: String, artifact_id: String) -> Self {
        Self {
            schema,
            artifact_id,
        }
    }

    pub async fn init_tables(&self, client: &Client) -> Result<()> {
        client
            .execute(
                &format!(
                    r#"
                CREATE TABLE IF NOT EXISTS "{}".index_catalog (
                    id BIGSERIAL PRIMARY KEY,
                    artifact_id TEXT NOT NULL,
                    path TEXT NOT NULL,
                    cache_key TEXT NOT NULL,
                    modified_ms BIGINT NOT NULL,
                    UNIQUE(artifact_id, path)
                )
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        client
            .execute(
                &format!(
                    r#"
                CREATE TABLE IF NOT EXISTS "{}".global_cache (
                    id BIGSERIAL PRIMARY KEY,
                    artifact_id TEXT NOT NULL,
                    cache_key TEXT NOT NULL,
                    path TEXT NOT NULL,
                    modified_ms BIGINT NOT NULL,
                    UNIQUE(artifact_id, cache_key)
                )
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        client
            .execute(
                &format!(
                    r#"
                CREATE TABLE IF NOT EXISTS "{}".chunks (
                    id BIGSERIAL PRIMARY KEY,
                    path TEXT NOT NULL,
                    cache_key TEXT NOT NULL,
                    idx INTEGER NOT NULL,
                    start_line INTEGER NOT NULL,
                    end_line INTEGER NOT NULL,
                    content TEXT NOT NULL
                )
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        // GIN index for fast full-text search over code chunks
        client
            .execute(
                &format!(
                    r#"
                CREATE INDEX IF NOT EXISTS idx_{schema_bare}_chunks_fts
                ON "{schema}".chunks USING GIN (to_tsvector('simple', content))
                "#,
                    schema = self.schema,
                    schema_bare = self.schema.replace('-', "_"),
                ),
                &[],
            )
            .await
            .ok(); // non-fatal: search still works without it, just slower

        client
            .execute(
                &format!(
                    r#"
                CREATE TABLE IF NOT EXISTS "{}".code_symbols (
                    id BIGSERIAL PRIMARY KEY,
                    path TEXT NOT NULL,
                    cache_key TEXT NOT NULL,
                    symbol_name TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    line_number INTEGER NOT NULL,
                    end_line INTEGER NOT NULL,
                    signature TEXT
                )
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        client
            .execute(
                &format!(
                    r#"
                CREATE TABLE IF NOT EXISTS "{}".symbol_refs (
                    id BIGSERIAL PRIMARY KEY,
                    path TEXT NOT NULL,
                    symbol_name TEXT NOT NULL,
                    line_number INTEGER NOT NULL
                )
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        client
            .execute(
                &format!(
                    r#"
                CREATE TABLE IF NOT EXISTS "{}".file_imports (
                    id BIGSERIAL PRIMARY KEY,
                    source_path TEXT NOT NULL,
                    target_path TEXT NOT NULL
                )
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        Ok(())
    }

    pub async fn refresh(
        &self,
        client: &Client,
        current_files: HashMap<String, PathAndCacheKey>,
    ) -> Result<RefreshIndexResults> {
        let state = IndexState::load(client, &self.schema, &self.artifact_id).await?;
        let diff = state.compute_diff(&current_files);

        for item in &diff.del {
            self.delete_file(client, &item.path).await?;
        }

        for item in &diff.remove_tag {
            self.remove_tag(client, &item.path).await?;
        }

        for item in &diff.add_tag {
            self.add_tag(client, &item.path, &item.cache_key).await?;
        }

        Ok(diff)
    }

    pub async fn delete_file(&self, client: &Client, path: &str) -> Result<()> {
        client
            .execute(
                &format!(
                    "DELETE FROM \"{}\".index_catalog WHERE path = $1 AND artifact_id = $2",
                    self.schema
                ),
                &[&path, &self.artifact_id],
            )
            .await?;

        client
            .execute(
                &format!("DELETE FROM \"{}\".chunks WHERE path = $1", self.schema),
                &[&path],
            )
            .await?;

        client
            .execute(
                &format!(
                    "DELETE FROM \"{}\".code_symbols WHERE path = $1",
                    self.schema
                ),
                &[&path],
            )
            .await?;

        client
            .execute(
                &format!(
                    "DELETE FROM \"{}\".symbol_refs WHERE path = $1",
                    self.schema
                ),
                &[&path],
            )
            .await?;

        Ok(())
    }

    pub async fn remove_tag(&self, client: &Client, path: &str) -> Result<()> {
        client
            .execute(
                &format!(
                    "DELETE FROM \"{}\".index_catalog WHERE path = $1 AND artifact_id = $2",
                    self.schema
                ),
                &[&path, &self.artifact_id],
            )
            .await?;
        Ok(())
    }

    pub async fn add_tag(&self, client: &Client, path: &str, cache_key: &str) -> Result<()> {
        let modified_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;

        client
            .execute(
                &format!(
                    r#"
                INSERT INTO "{}".index_catalog (artifact_id, path, cache_key, modified_ms)
                VALUES ($1, $2, $3, $4)
                ON CONFLICT(artifact_id, path) DO UPDATE SET cache_key = $3, modified_ms = $4
                "#,
                    self.schema
                ),
                &[&self.artifact_id, &path, &cache_key, &modified_ms],
            )
            .await?;

        Ok(())
    }

    pub async fn save_chunks_batch(
        &self,
        tx: &tokio_postgres::Transaction<'_>,
        path: &str,
        cache_key: &str,
        chunks: &[crate::indexer::chunk::Chunk],
    ) -> Result<()> {
        if chunks.is_empty() {
            return Ok(());
        }
        let stmt = tx
            .prepare(&format!(
                r#"
                INSERT INTO "{}".chunks (path, cache_key, idx, start_line, end_line, content)
                VALUES ($1, $2, $3, $4, $5, $6)
                "#,
                self.schema
            ))
            .await?;
        for (idx, chunk) in chunks.iter().enumerate() {
            tx.execute(
                &stmt,
                &[
                    &path,
                    &cache_key,
                    &(idx as i32),
                    &(chunk.start_line as i32),
                    &(chunk.end_line as i32),
                    &chunk.content,
                ],
            )
            .await?;
        }
        Ok(())
    }

    pub async fn save_symbols_batch(
        &self,
        tx: &tokio_postgres::Transaction<'_>,
        path: &str,
        cache_key: &str,
        symbols: &[crate::indexer::Tag],
    ) -> Result<()> {
        if symbols.is_empty() {
            return Ok(());
        }
        let stmt = tx.prepare(
            &format!(
                r#"
                INSERT INTO "{}".code_symbols (path, cache_key, symbol_name, kind, line_number, end_line, signature)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                "#,
                self.schema
            ),
        ).await?;
        for sym in symbols {
            tx.execute(
                &stmt,
                &[
                    &path,
                    &cache_key,
                    &sym.name,
                    &sym.kind,
                    &(sym.line as i32),
                    &(sym.end_line as i32),
                    &sym.signature,
                ],
            )
            .await?;
        }
        Ok(())
    }

    pub async fn add_tag_in_tx(
        &self,
        tx: &tokio_postgres::Transaction<'_>,
        path: &str,
        cache_key: &str,
    ) -> Result<()> {
        let modified_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;

        tx.execute(
            &format!(
                r#"
                INSERT INTO "{}".index_catalog (artifact_id, path, cache_key, modified_ms)
                VALUES ($1, $2, $3, $4)
                ON CONFLICT(artifact_id, path) DO UPDATE SET cache_key = $3, modified_ms = $4
                "#,
                self.schema
            ),
            &[&self.artifact_id, &path, &cache_key, &modified_ms],
        )
        .await?;

        Ok(())
    }
}
