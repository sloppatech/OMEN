pub struct RepoMapFocusTool;
#[async_trait]
impl Tool for RepoMapFocusTool {
    fn name(&self) -> &str { "repo_map_focus" }
    fn description(&self) -> &str { "Generate a detailed repo map for a specific set of files. Returns all symbols (with signatures) for the given files, plus their direct dependencies (files they import from). Use this when you need deep detail on a specific part of the codebase." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "files": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "List of file paths (relative to project root) to focus on."
                },
                "include_deps": {
                    "type": "boolean",
                    "description": "If true (default), also include top-level symbols from files these files import."
                },
                "representation": {
                    "type": "string",
                    "description": "Optional Rust-only representation to append for each primary file: code | ast_nit | hybrid. Defaults to code."
                },
                "ast_max_nodes": {
                    "type": "integer",
                    "description": "Max AST nodes before truncation when representation includes ast_nit. Defaults to 50000."
                },
                "ast_max_output_chars": {
                    "type": "integer",
                    "description": "Max AST output chars before truncation when representation includes ast_nit. Defaults to 200000."
                },
                "ast_max_leaf_text_len": {
                    "type": "integer",
                    "description": "Max captured identifier/literal length in AST(NIT). Defaults to 80."
                }
            },
            "required": ["files"]
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let files: Vec<String> = args["files"].as_array()
            .ok_or_else(|| anyhow::anyhow!("Missing files"))?
            .iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
        if files.is_empty() { return Err(anyhow::anyhow!("files list is empty")); }
        let include_deps = args["include_deps"].as_bool().unwrap_or(true);
        let representation = parse_representation(&args);
        let ast_max_nodes = args["ast_max_nodes"].as_u64().unwrap_or(50_000) as usize;
        let ast_max_output_chars = args["ast_max_output_chars"].as_u64().unwrap_or(200_000) as usize;
        let ast_max_leaf_text_len = args["ast_max_leaf_text_len"].as_u64().unwrap_or(80) as usize;

        match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
                let module_summaries = load_module_summary_index(&cwd);

                let mut out = String::new();
                let mut dep_files: HashSet<String> = HashSet::new();
                let mut announced_modules: HashSet<String> = HashSet::new();

                // Primary files — full symbol list with signatures.
                for file in &files {
                    let module_key = module_key_for_file(file);
                    if announced_modules.insert(module_key.clone()) {
                        if let Some(summary) = module_summaries.get(&module_key) {
                            out.push_str(&format!(
                                "{}\n",
                                format_module_summary_annotation(&module_key, summary)
                            ));
                        }
                    }
                    let sym_rows = client.query(
                        &format!(
                            r#"SELECT symbol_name, kind, line_number, end_line, signature
                               FROM "{}".code_symbols WHERE path=$1 ORDER BY line_number"#,
                            schema
                        ),
                        &[file],
                    ).await?;

                    if sym_rows.is_empty() {
                        out.push_str(&format!("# {} (not indexed or no symbols)\n\n", file));
                        continue;
                    }
                    out.push_str(&format!("# {}\n", file));
                    for sr in &sym_rows {
                        let sym: String = sr.get(0);
                        let kind: String = sr.get(1);
                        let line: i32 = sr.get(2);
                        let end_line: Option<i32> = sr.get(3);
                        let sig: Option<String> = sr.get(4);
                        out.push_str(&format!("  {}:{} [{}] {}", file, line, kind, sym));
                        if let Some(end) = end_line { out.push_str(&format!("–{}", end)); }
                        if let Some(s) = sig { out.push_str(&format!(" — {}", s.trim())); }
                        out.push('\n');
                    }
                    out.push('\n');

                    if representation != CodeRepresentation::Code {
                        let full_path = {
                            let p = std::path::PathBuf::from(file);
                            if p.is_absolute() { p } else { cwd.join(file) }
                        };
                        let validated = validate_path(&full_path.to_string_lossy(), security);
                        if let Ok(validated) = validated {
                            if validated.extension().and_then(|e| e.to_str()).unwrap_or("") == "rs" {
                                if let Ok(src) = fs::read_to_string(&validated) {
                                    if let Ok((ast, stats)) = crate::indexer::serialize_rust_ast_nit(
                                        &src,
                                        crate::indexer::AstNitOptions {
                                            include_unnamed: false,
                                            max_nodes: ast_max_nodes,
                                            max_output_chars: ast_max_output_chars,
                                            max_leaf_text_len: ast_max_leaf_text_len,
                                        },
                                    ) {
                                        out.push_str(&format!(
                                            "## AST(NIT) for {}\n(nodes_emitted={}, truncated_by_nodes={}, truncated_by_chars={})\n\n```ast-nit\n{}\n```\n\n",
                                            file,
                                            stats.nodes_emitted,
                                            stats.truncated_by_nodes,
                                            stats.truncated_by_chars,
                                            ast
                                        ));
                                    }
                                }
                            }
                        }
                    }

                    // Collect deps.
                    if include_deps {
                        let dep_rows = client.query(
                            &format!(
                                r#"SELECT target_path FROM "{}".file_imports WHERE source_path=$1"#,
                                schema
                            ),
                            &[file],
                        ).await?;
                        for dr in dep_rows {
                            let dep: String = dr.get(0);
                            if !files.contains(&dep) { dep_files.insert(dep); }
                        }
                    }
                }

                // Dependency files — top-level only.
                if !dep_files.is_empty() {
                    out.push_str("## Dependencies\n\n");
                    let mut sorted_deps: Vec<String> = dep_files.into_iter().collect();
                    sorted_deps.sort();
                    for dep in &sorted_deps {
                        let module_key = module_key_for_file(dep);
                        if announced_modules.insert(module_key.clone()) {
                            if let Some(summary) = module_summaries.get(&module_key) {
                                out.push_str(&format!(
                                    "{}\n",
                                    format_module_summary_annotation(&module_key, summary)
                                ));
                            }
                        }
                        let sym_rows = client.query(
                            &format!(
                                r#"SELECT symbol_name, kind, line_number FROM "{}".code_symbols
                                   WHERE path=$1 AND kind IN ('fn','struct','enum','trait','impl','type','const','macro','mod')
                                   ORDER BY line_number LIMIT 20"#,
                                schema
                            ),
                            &[dep],
                        ).await?;
                        out.push_str(&format!("# {} (dep)\n", dep));
                        for sr in &sym_rows {
                            let sym: String = sr.get(0);
                            let kind: String = sr.get(1);
                            let line: i32 = sr.get(2);
                            out.push_str(&format!("  {}:{} [{}] {}\n", dep, line, kind, sym));
                        }
                        out.push('\n');
                    }
                }

                if out.is_empty() {
                    Ok("No symbols found for the specified files. Ensure the codebase is indexed.".to_string())
                } else {
                    Ok(out)
                }
            }
            crate::config::StorageBackend::Sqlite => {
                Err(anyhow::anyhow!("SQLite backend not supported for repo_map_focus"))
            }
        }
    }
}
