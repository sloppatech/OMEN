pub struct MemoryDeleteTool;
#[async_trait]
impl Tool for MemoryDeleteTool {
    fn name(&self) -> &str { "memory_delete" }
    fn description(&self) -> &str { "Delete one or more memory items by ID. Use memory_search first to find the IDs of stale or incorrect memories." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "ids": { "type": "array", "items": { "type": "string" }, "description": "List of memory item IDs to delete." },
                "scope": { "type": "string", "description": "Memory scope: 'global' or 'project' (default 'project')." }
            },
            "required": ["ids"]
        })
    }
    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.memory.enabled {
            return Err(anyhow::anyhow!("Memory is disabled (memory.enabled=false)."));
        }
        let ids: Vec<String> = args["ids"].as_array()
            .ok_or_else(|| anyhow::anyhow!("Missing ids"))?
            .iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
        if ids.is_empty() {
            return Err(anyhow::anyhow!("ids list is empty"));
        }
        let scope = args["scope"].as_str().unwrap_or("project").to_string();

        let deleted = match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                let project_id: &str = if scope == "global" { "" } else { proj.as_str() };
                let mut n = 0u64;
                for id in &ids {
                    let id_uuid: uuid::Uuid = id.parse()
                        .map_err(|_| anyhow::anyhow!("Invalid UUID: {}", id))?;
                    n += client.execute(
                        &format!(r#"DELETE FROM "{}".memory_items WHERE id=$1 AND scope=$2 AND project_id=$3"#, schema),
                        &[&id_uuid, &scope, &project_id],
                    ).await?;
                }
                n as usize
            }
            crate::config::StorageBackend::Sqlite => {
                let db_path = match scope.as_str() {
                    "global" => crate::paths::memory_db_file()?,
                    _ => crate::paths::project_memory_db_file_for_cwd()?,
                };
                let ids_clone = ids.clone();
                tokio::task::spawn_blocking(move || -> Result<usize> {
                    let conn = crate::memory::open_db(&db_path)?;
                    let mut n = 0usize;
                    for id in &ids_clone {
                        n += conn.execute("DELETE FROM memory_items WHERE id=?1", rusqlite::params![id])?;
                        let _ = conn.execute("DELETE FROM memory_fts WHERE id=?1", rusqlite::params![id]);
                    }
                    Ok(n)
                }).await??
            }
        };

        Ok(format!("Deleted {} memory item(s).", deleted))
    }
}

