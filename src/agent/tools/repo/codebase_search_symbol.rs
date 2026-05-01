pub struct CodebaseSearchSymbolTool;
#[async_trait]
impl Tool for CodebaseSearchSymbolTool {
    fn name(&self) -> &str { "codebase_search_symbol" }
    fn description(&self) -> &str { "Exact symbol lookup by name in the codebase index. Finds functions, structs, enums, traits, impls, etc. by their exact name (or prefix). Returns file path, line number, kind, and signature. Faster and more precise than codebase_search for when you know the exact symbol name." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "name": { "type": "string", "description": "Exact symbol name or prefix to search for." },
                "kind": { "type": "string", "description": "Filter by symbol kind: 'fn', 'struct', 'enum', 'trait', 'impl', 'type', 'const', 'macro', etc. Optional." },
                "exact": { "type": "boolean", "description": "If true, require exact name match (case-sensitive). Default false (prefix/case-insensitive)." },
                "max_results": { "type": "integer", "description": "Maximum results (default 20)." }
            },
            "required": ["name"]
        })
    }
    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        let name = args["name"].as_str().ok_or_else(|| anyhow::anyhow!("Missing name"))?.trim().to_string();
        if name.is_empty() { return Err(anyhow::anyhow!("name must not be empty")); }
        let kind_filter = args["kind"].as_str().map(|s| s.to_string());
        let exact = args["exact"].as_bool().unwrap_or(false);
        let max = args["max_results"].as_u64().unwrap_or(20).clamp(1, 100) as i64;

        match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;

                let kind_clause = if let Some(ref k) = kind_filter {
                    format!(" AND kind = '{}'", k.replace('\'', "''"))
                } else {
                    String::new()
                };
                let name_clause = if exact {
                    "symbol_name = $1".to_string()
                } else {
                    "symbol_name ILIKE $1".to_string()
                };
                let pattern = if exact { name.clone() } else { format!("{}%", name) };

                let sql = format!(
                    r#"SELECT path, symbol_name, kind, line_number, end_line, signature
                       FROM "{}".code_symbols
                       WHERE {}{} ORDER BY
                         CASE WHEN symbol_name = $1 THEN 0 ELSE 1 END,
                         path, line_number
                       LIMIT $2"#,
                    schema, name_clause, kind_clause
                );

                let rows = client.query(&sql, &[&pattern, &max]).await?;
                if rows.is_empty() {
                    return Ok(format!("No symbols found matching '{}'.", name));
                }

                let mut out = format!("Symbols matching '{}':\n\n", name);
                for row in &rows {
                    let path: String = row.get(0);
                    let sym: String = row.get(1);
                    let kind: String = row.get(2);
                    let line: i32 = row.get(3);
                    let end_line: Option<i32> = row.get(4);
                    let sig: Option<String> = row.get(5);
                    out.push_str(&format!("{}:{} [{}] {}", path, line, kind, sym));
                    if let Some(end) = end_line { out.push_str(&format!("–{}", end)); }
                    if let Some(s) = sig { out.push_str(&format!("\n  {}", s.trim())); }
                    out.push('\n');
                }
                Ok(out)
            }
            crate::config::StorageBackend::Sqlite => {
                Err(anyhow::anyhow!("SQLite backend not supported for codebase_search_symbol"))
            }
        }
    }
}

