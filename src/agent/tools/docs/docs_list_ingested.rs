pub struct DocsListIngestedTool;
#[async_trait]
impl Tool for DocsListIngestedTool {
    fn name(&self) -> &str { "docs_list_ingested" }
    fn description(&self) -> &str {
        "List all crates ingested into the docs database, with item counts. \
        Useful for understanding what documentation is available for search."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "scope": {
                    "type": "string",
                    "description": "'global' (default), 'project', or 'any' (both)."
                }
            }
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String> {
        let scope = args["scope"].as_str().unwrap_or("global");

        let mut sections: Vec<String> = Vec::new();

        let query_db = |db_path: std::path::PathBuf, label: &str| -> String {
            let conn = match crate::docs::open_global_db(&db_path) {
                Ok(c) => c,
                Err(e) => return format!("{}: error opening DB: {}", label, e),
            };
            match crate::docs::list_ingested(&conn) {
                Err(e) => format!("{}: query error: {}", label, e),
                Ok(rows) if rows.is_empty() => format!("{}: (empty)", label),
                Ok(rows) => {
                    let mut lines = vec![format!("{}:", label)];
                    for (krate, count, rv) in rows {
                        let version = rv.map(|v| format!(" [{}]", v)).unwrap_or_default();
                        lines.push(format!("  {}{} — {} items", krate, version, count));
                    }
                    lines.join("\n")
                }
            }
        };

        match scope {
            "project" => {
                if let Ok(p) = crate::paths::project_docs_db_file_for_cwd() {
                    sections.push(query_db(p, "Project scope"));
                }
            }
            "any" => {
                if let Ok(p) = crate::paths::docs_db_file() {
                    sections.push(query_db(p, "Global scope"));
                }
                if let Ok(p) = crate::paths::project_docs_db_file_for_cwd() {
                    sections.push(query_db(p, "Project scope"));
                }
            }
            _ => {
                if let Ok(p) = crate::paths::docs_db_file() {
                    sections.push(query_db(p, "Global scope"));
                }
            }
        }

        if sections.is_empty() {
            Ok("No docs databases found.".to_string())
        } else {
            Ok(sections.join("\n\n"))
        }
    }
}

