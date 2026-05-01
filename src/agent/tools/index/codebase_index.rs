pub struct CodebaseIndexTool {
    pub event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
}
#[async_trait]
impl Tool for CodebaseIndexTool {
    fn name(&self) -> &str { "codebase_index" }
    fn description(&self) -> &str { "Index the codebase for semantic search and symbol extraction. Walks the project directory, parses files with tree-sitter, extracts symbols (functions, structs, enums, traits, etc.), creates chunks, and stores everything in the database. Supports incremental updates - only re-indexes changed files." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Root directory to index. Defaults to current working directory."
                },
                "force": {
                    "type": "boolean",
                    "description": "If true, rebuild the entire index from scratch. Defaults to false (incremental)."
                }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let force = args["force"].as_bool().unwrap_or(false);
        let root = validate_path(path_str, security)?;

        let storage = match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (mut client, schema) = pg_connect(config).await?;
                let indexer = crate::indexer::codebase::CodebaseIndexer::new(
                    schema.clone(),
                    "chunks".to_string(),
                );
                indexer.init_tables(&client).await?;

                let mut current_files = std::collections::HashMap::new();
                let walker = ignore::WalkBuilder::new(&root)
                    .standard_filters(true)
                    .build();

                let mut count = 0;
                let mut indexed = 0;
                for entry in walker {
                    let entry = match entry {
                        Ok(e) => e,
                        Err(_) => continue,
                    };
                    if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
                        continue;
                    }
                    let path = entry.path();
                    if !path.extension().map(|e| e == "rs").unwrap_or(false) {
                        continue;
                    }
                    let content = match std::fs::read_to_string(path) {
                        Ok(c) => c,
                        Err(_) => continue,
                    };
                    let rel_path = path.strip_prefix(&root).unwrap_or(path).to_string_lossy().to_string();
                    let cache_key = crate::indexer::codebase::compute_cache_key(&content);
                    current_files.insert(rel_path.clone(), crate::indexer::codebase::PathAndCacheKey {
                        path: rel_path,
                        cache_key,
                    });
                    count += 1;
                }

                if let Some(ref bus) = self.event_bus {
                    let _ = bus.publish(crate::app_core::events::AppEvent::System(
                        crate::app_core::events::SystemEvent::IndexStarted,
                    ));
                }

                let diff = if force {
                    crate::indexer::codebase::RefreshIndexResults {
                        compute: current_files.values().cloned().collect(),
                        del: Vec::new(),
                        add_tag: Vec::new(),
                        remove_tag: Vec::new(),
                    }
                } else {
                    indexer.refresh(&client, current_files.clone()).await?
                };

                let total_to_index = diff.compute.len();

                // Handle deletions and remove_tags first (outside main transaction)
                for item in &diff.del {
                    indexer.delete_file(&client, &item.path).await?;
                }
                for item in &diff.remove_tag {
                    indexer.remove_tag(&client, &item.path).await?;
                }
                for item in &diff.add_tag {
                    indexer.add_tag(&client, &item.path, &item.cache_key).await?;
                }

                // Process files in a single transaction to reduce round-trips
                let tx = client.transaction().await?;
                for item in &diff.compute {
                    let full_path = root.join(&item.path);
                    let content = match std::fs::read_to_string(&full_path) {
                        Ok(c) => c,
                        Err(_) => continue,
                    };
                    let path = Path::new(&full_path);
                    let chunks = crate::indexer::chunk::chunk_document(path, &content);
                    let symbols = crate::indexer::extract_tags(path, &content)?;
                    // Skip symbol refs - repo_map doesn't use them and they're the worst offender
                    // let refs = extract_rust_references(&content);

                    indexer.save_chunks_batch(&tx, &item.path, &item.cache_key, &chunks).await?;
                    indexer.save_symbols_batch(&tx, &item.path, &item.cache_key, &symbols).await?;
                    // indexer.save_symbol_refs_batch(&tx, &item.path, &refs).await?;
                    indexer.add_tag_in_tx(&tx, &item.path, &item.cache_key).await?;
                    indexed += 1;

                    if let Some(ref bus) = self.event_bus {
                        let _ = bus.publish(crate::app_core::events::AppEvent::System(
                            crate::app_core::events::SystemEvent::IndexProgress {
                                files_done: indexed,
                                files_total: total_to_index,
                                current_file: item.path.clone(),
                            },
                        ));
                    }

                    // Yield to async runtime every file to prevent blocking
                    tokio::task::yield_now().await;
                }
                tx.commit().await?;

                if let Some(ref bus) = self.event_bus {
                    let _ = bus.publish(crate::app_core::events::AppEvent::System(
                        crate::app_core::events::SystemEvent::IndexCompleted,
                    ));
                }

                format!("Indexed {} files ({} total discovered)", indexed, count)
            }
            crate::config::StorageBackend::Sqlite => {
                "SQLite backend not yet supported for codebase indexing".to_string()
            }
        };

        Ok(storage)
    }
}

