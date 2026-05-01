pub struct ScpPlanTool;

#[async_trait]
impl Tool for ScpPlanTool {
    fn name(&self) -> &str { "scp_plan" }

    fn description(&self) -> &str {
        "Deterministically plan an SCP (file list + representation) using GraphStore symbol matches and neighbor expansion. Optionally builds the SCP via scp_build."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Natural language query to plan context for." },
                "seed_files": { "type": "array", "items": { "type": "string" }, "description": "Optional seed files to force-include." },
                "max_files": { "type": "integer", "description": "Max files in planned SCP (default 12)." },
                "representation": { "type": "string", "description": "code | ast_nit | hybrid. Defaults to code." },
                "build": { "type": "boolean", "description": "If true, also run scp_build with planned files and return its result. Defaults to false." },
                "output_dir": { "type": "string", "description": "Forwarded to scp_build when build=true. Defaults to './SCP'." }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        use crate::graphstore::GraphStore;

        let query = args["query"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing query"))?
            .trim()
            .to_string();
        if query.is_empty() {
            return Err(anyhow::anyhow!("query must not be empty"));
        }

        let seed_files: Vec<String> = args["seed_files"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let max_files = args["max_files"].as_u64().unwrap_or(12).clamp(1, 60) as usize;
        let representation = parse_representation(&args);
        let build = args["build"].as_bool().unwrap_or(false);
        let output_dir = args["output_dir"].as_str().unwrap_or("./SCP").to_string();

        let store: Arc<dyn GraphStore> = match config.storage.backend {
            crate::config::StorageBackend::Sqlite => {
                let db_path = crate::paths::sqlite_storage_db_path(config)?;
                Arc::new(crate::graphstore::sqlite::SqliteGraphStore::new(db_path)?)
            }
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                Arc::new(crate::graphstore::postgres::PostgresGraphStore::new(client, schema))
            }
        };
        store.init().await?;

        let plan = crate::graphstore::planning::plan_files_for_query(store.as_ref(), &query, &seed_files, max_files).await?;
        if plan.items.is_empty() {
            return Ok("scp_plan: no files selected (GraphStore may be empty; run graph_index first).".to_string());
        }

        let files: Vec<String> = plan.items.iter().map(|i| i.path.clone()).collect();

        let mut out = String::new();
        out.push_str(&format!("scp_plan: {} files (rep={:?})\n\n", files.len(), representation));
        for i in plan.items.iter() {
            out.push_str(&format!("- {} (score {})\n", i.path, i.score));
            for r in i.reasons.iter().take(6) {
                out.push_str(&format!("  - {}\n", r));
            }
        }

        out.push_str("\nRecommended scp_build args:\n");
        out.push_str(&format!(
            "{}\n",
            serde_json::json!({
                "files": files,
                "representation": match representation {
                    CodeRepresentation::Code => "code",
                    CodeRepresentation::AstNit => "ast_nit",
                    CodeRepresentation::Hybrid => "hybrid",
                },
                "output_dir": output_dir
            })
        ));

        if build {
            let tool = ScpBuildTool;
            let scp_args = serde_json::json!({
                "files": files.clone(),
                "representation": match representation {
                    CodeRepresentation::Code => "code",
                    CodeRepresentation::AstNit => "ast_nit",
                    CodeRepresentation::Hybrid => "hybrid",
                },
                "output_dir": output_dir
            });
            let built = tool.execute(scp_args, security, config).await?;
            out.push_str("\nBuilt SCP:\n");
            out.push_str(&built);
            out.push('\n');
        }

        Ok(out)
    }
}
