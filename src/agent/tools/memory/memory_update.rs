pub struct MemoryUpdateTool;
#[async_trait]
impl Tool for MemoryUpdateTool {
    fn name(&self) -> &str { "memory_update" }
    fn description(&self) -> &str { "Update the content and/or tags of an existing memory item by ID. Use memory_search to find the ID first." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "id": { "type": "string", "description": "ID of the memory item to update." },
                "content": { "type": "string", "description": "New content (replaces existing)." },
                "tags": { "type": "array", "items": { "type": "string" }, "description": "New tags (replaces existing)." },
                "scope": { "type": "string", "description": "Memory scope: 'global' or 'project' (default 'project')." }
            },
            "required": ["id"]
        })
    }
    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.memory.enabled {
            return Err(anyhow::anyhow!("Memory is disabled (memory.enabled=false)."));
        }
        let id = args["id"].as_str().ok_or_else(|| anyhow::anyhow!("Missing id"))?.to_string();
        let scope = args["scope"].as_str().unwrap_or("project").to_string();
        let new_content = args["content"].as_str().map(|s| s.to_string());
        let new_tags: Option<Vec<String>> = args["tags"].as_array().map(|a| {
            a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()
        });

        if new_content.is_none() && new_tags.is_none() {
            return Err(anyhow::anyhow!("Provide at least one of: content, tags"));
        }

        match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                let project_id: &str = if scope == "global" { "" } else { proj.as_str() };
                let id_uuid: uuid::Uuid = id.parse()
                    .map_err(|_| anyhow::anyhow!("Invalid UUID: {}", id))?;
                if let Some(ref c) = new_content {
                    client.execute(
                        &format!(r#"UPDATE "{}".memory_items SET content=$1 WHERE id=$2 AND scope=$3 AND project_id=$4"#, schema),
                        &[c, &id_uuid, &scope, &project_id],
                    ).await?;
                }
                if let Some(ref t) = new_tags {
                    let tags_pg = tokio_postgres::types::Json(t.clone());
                    client.execute(
                        &format!(r#"UPDATE "{}".memory_items SET tags=$1::jsonb WHERE id=$2 AND scope=$3 AND project_id=$4"#, schema),
                        &[&tags_pg, &id_uuid, &scope, &project_id],
                    ).await?;
                }
            }
            crate::config::StorageBackend::Sqlite => {
                let db_path = match scope.as_str() {
                    "global" => crate::paths::memory_db_file()?,
                    _ => crate::paths::project_memory_db_file_for_cwd()?,
                };
                let id_c = id.clone();
                let content_c = new_content.clone();
                let tags_c = new_tags.clone();
                tokio::task::spawn_blocking(move || -> Result<()> {
                    let conn = crate::memory::open_db(&db_path)?;
                    if let Some(c) = content_c {
                        conn.execute("UPDATE memory_items SET content=?1 WHERE id=?2",
                            rusqlite::params![c, id_c])?;
                        let _ = conn.execute("UPDATE memory_fts SET content=?1 WHERE id=?2",
                            rusqlite::params![c, id_c]);
                    }
                    if let Some(t) = tags_c {
                        let tags_json = serde_json::to_string(&t).unwrap_or_else(|_| "[]".into());
                        conn.execute("UPDATE memory_items SET tags=?1 WHERE id=?2",
                            rusqlite::params![tags_json, id_c])?;
                    }
                    Ok(())
                }).await??;
            }
        }

        Ok(format!("Updated memory item {}.", id))
    }
}

