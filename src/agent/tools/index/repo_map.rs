pub struct RepoMapTool;
#[async_trait]
impl Tool for RepoMapTool {
    fn name(&self) -> &str { "repo_map" }
    fn description(&self) -> &str { "Generate a concise, token-efficient map of the entire repository. Extracts key symbols (functions, structs, traits, etc.) and uses PageRank to rank files by importance. Returns a structured overview of the codebase that helps understand project architecture without reading every file." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Root directory to map. Defaults to current working directory."
                },
                "representation": {
                    "type": "string",
                    "description": "Reserved for Phase 4 (ADR 0003): code | ast_nit | hybrid. Currently repo_map output is symbol-based and representation-agnostic."
                },
                "max_tokens": {
                    "type": "integer",
                    "description": "Maximum tokens for the map output. Defaults to 1024."
                },
                "mentioned_idents": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Identifiers mentioned in the current chat to boost relevance."
                },
                "chat_files": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Files currently in the chat to boost their importance."
                }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let max_tokens = args["max_tokens"].as_u64().unwrap_or(1024) as usize;
        let root = validate_path(path_str, security)?;
        let module_summaries = load_module_summary_index(&root);

        let mentioned_idents: HashSet<String> = args["mentioned_idents"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();

        let chat_files: HashSet<String> = args["chat_files"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();

        let map = match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let repomap = crate::indexer::repomap::RepoMap::new(client, schema);
                let repomap_config = crate::indexer::repomap::RepoMapConfig {
                    max_tokens,
                    ..Default::default()
                };
                repomap.generate(&root, &repomap_config, &mentioned_idents, &chat_files).await?
            }
            crate::config::StorageBackend::Sqlite => {
                "SQLite backend not yet supported for repo map".to_string()
            }
        };

        if map.is_empty() {
            Ok("Repository map is empty. Run codebase_index first to populate the index.".to_string())
        } else {
            Ok(annotate_repo_map_text(&root, &map, &module_summaries))
        }
    }
}
