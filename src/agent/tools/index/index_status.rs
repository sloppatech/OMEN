pub struct IndexStatusTool;
#[async_trait]
impl Tool for IndexStatusTool {
    fn name(&self) -> &str { "index_status" }
    fn description(&self) -> &str { "Check whether the codebase index is up-to-date without rebuilding it. Reports total indexed files, how many on-disk files are new/modified/deleted since the last index run, and the last indexed file count. Use this before deciding whether to run codebase_index." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Root directory to check. Defaults to current working directory."
                }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let root = validate_path(path_str, security)?;

        match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let indexer = crate::indexer::codebase::CodebaseIndexer::new(
                    schema.clone(),
                    "chunks".to_string(),
                );
                indexer.init_tables(&client).await?;

                // Walk current files
                let mut current_files = std::collections::HashMap::new();
                let walker = ignore::WalkBuilder::new(&root).standard_filters(true).build();
                for entry in walker.flatten() {
                    if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) { continue; }
                    let path = entry.path();
                    if !path.extension().map(|e| e == "rs").unwrap_or(false) { continue; }
                    let content = match std::fs::read_to_string(path) { Ok(c) => c, Err(_) => continue };
                    let rel = path.strip_prefix(&root).unwrap_or(path).to_string_lossy().to_string();
                    let cache_key = crate::indexer::codebase::compute_cache_key(&content);
                    current_files.insert(rel.clone(), crate::indexer::codebase::PathAndCacheKey { path: rel, cache_key });
                }
                let total_disk = current_files.len();

                let diff = indexer.refresh(&client, current_files).await?;

                // Count indexed files from catalog
                let indexed_count: i64 = client.query_one(
                    &format!(r#"SELECT COUNT(*) FROM "{}".index_catalog"#, schema), &[]
                ).await.map(|r| r.get(0)).unwrap_or(0);

                let stale = diff.compute.len();
                let removed = diff.del.len();
                let cached = diff.add_tag.len();

                if stale == 0 && removed == 0 {
                    Ok(format!(
                        "Index is up-to-date. {} files indexed, {} files on disk.",
                        indexed_count, total_disk
                    ))
                } else {
                    Ok(format!(
                        "Index is stale. {} files indexed, {} on disk. {} modified/new (need re-index), {} deleted, {} unchanged (cached).",
                        indexed_count, total_disk, stale, removed, cached
                    ))
                }
            }
            crate::config::StorageBackend::Sqlite => {
                Err(anyhow::anyhow!("SQLite backend not supported for index_status"))
            }
        }
    }
}

