pub struct RepoMapLiteTool;
#[async_trait]
impl Tool for RepoMapLiteTool {
    fn name(&self) -> &str { "repo_map_lite" }
    fn description(&self) -> &str { "Generate a lightweight repository overview: just the file tree and top-level module/struct/trait/fn names per file. Much faster and cheaper than repo_map. Use this for a quick orientation to the project structure." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Root directory. Defaults to current working directory." },
                "representation": { "type": "string", "description": "Reserved for Phase 4 (ADR 0003): code | ast_nit | hybrid. Currently repo_map_lite output is symbol/tree based." },
                "max_files": { "type": "integer", "description": "Maximum files to list (default 200)." }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let root = validate_path(path_str, security)?;
        let max_files = args["max_files"].as_u64().unwrap_or(200) as usize;
        let module_summaries = load_module_summary_index(&root);

        match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;

                // Get all indexed files with their top-level symbols (kind = fn/struct/enum/trait/impl/type/const/macro only).
                let rows = client.query(
                    &format!(
                        r#"SELECT DISTINCT path FROM "{}".index_catalog ORDER BY path LIMIT $1"#,
                        schema
                    ),
                    &[&(max_files as i64)],
                ).await?;

                if rows.is_empty() {
                    return Ok("No files in index. Run codebase_index first.".to_string());
                }

                let mut out = String::new();
                let mut last_module: Option<String> = None;
                for row in &rows {
                    let path: String = row.get(0);
                    let module_key = module_key_for_file(&path);
                    if last_module.as_deref() != Some(module_key.as_str()) {
                        if let Some(summary) = module_summaries.get(&module_key) {
                            out.push_str(&format!(
                                "{}\n",
                                format_module_summary_annotation(&module_key, summary)
                            ));
                        }
                        last_module = Some(module_key);
                    }
                    out.push_str(&format!("{}\n", path));

                    // Top-level symbols for this file (line_number = 1 or kind is top-level).
                    let sym_rows = client.query(
                        &format!(
                            r#"SELECT symbol_name, kind FROM "{}".code_symbols
                               WHERE path=$1 AND kind IN ('fn','struct','enum','trait','impl','type','const','macro','mod')
                               ORDER BY line_number LIMIT 30"#,
                            schema
                        ),
                        &[&path],
                    ).await?;

                    for sr in &sym_rows {
                        let sym: String = sr.get(0);
                        let kind: String = sr.get(1);
                        out.push_str(&format!("  [{}] {}\n", kind, sym));
                    }
                }
                Ok(out)
            }
            crate::config::StorageBackend::Sqlite => {
                // Fall back to a plain file walk without DB.
                let walker = ignore::WalkBuilder::new(&root).standard_filters(true).build();
                let mut files: Vec<String> = walker.flatten()
                    .filter(|e| e.file_type().map(|ft| ft.is_file()).unwrap_or(false))
                    .filter(|e| e.path().extension().map(|x| x == "rs").unwrap_or(false))
                    .take(max_files)
                    .map(|e| e.path().strip_prefix(&root).unwrap_or(e.path()).to_string_lossy().to_string())
                    .collect();
                files.sort();
                let mut out = String::new();
                let mut last_module: Option<String> = None;
                for file in files {
                    let module_key = module_key_for_file(&file);
                    if last_module.as_deref() != Some(module_key.as_str()) {
                        if let Some(summary) = module_summaries.get(&module_key) {
                            out.push_str(&format!(
                                "{}\n",
                                format_module_summary_annotation(&module_key, summary)
                            ));
                        }
                        last_module = Some(module_key);
                    }
                    out.push_str(&file);
                    out.push('\n');
                }
                Ok(out.trim_end().to_string())
            }
        }
    }
}
