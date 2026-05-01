pub struct MemoryAddTool;
#[async_trait]
impl Tool for MemoryAddTool {
    fn name(&self) -> &str { "memory_add" }
    fn description(&self) -> &str { "Add a memory item (working/episodic/factual) to the global or project memory store. Optionally embed into Qdrant for semantic retrieval." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "tier": { "type": "string", "description": "Memory tier: 'working', 'episodic', or 'factual'." },
                "scope": { "type": "string", "description": "Memory scope: 'global' or 'project' (default 'project')." },
                "content": { "type": "string", "description": "Memory content to store." },
                "tags": { "type": "array", "items": { "type": "string" }, "description": "Optional tags." },
                "embed": { "type": "boolean", "description": "If true, embed into Qdrant (requires memory.embed_to_vectordb=true and vectordb.enabled=true)." }
            },
            "required": ["tier", "content"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.memory.enabled {
            return Err(anyhow::anyhow!("Memory is disabled (memory.enabled=false)."));
        }

        let tier = args["tier"].as_str().ok_or_else(|| anyhow::anyhow!("Missing tier"))?;
        let tier = crate::memory::MemoryTier::parse(tier).ok_or_else(|| anyhow::anyhow!("Invalid tier: {}", tier))?;
        let scope = args["scope"].as_str().unwrap_or("project");
        let content = args["content"].as_str().ok_or_else(|| anyhow::anyhow!("Missing content"))?;
        let tags: Vec<String> = args["tags"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let embed = args["embed"].as_bool().unwrap_or(false);

        let id = match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                let project_id: &str = if scope == "global" { "" } else { proj.as_str() };
                let id_uuid = uuid::Uuid::new_v4();
                let id = id_uuid.to_string();
                let tags_pg = tokio_postgres::types::Json(tags.clone());
                client
                    .execute(
                        &format!(
                            r#"
                            INSERT INTO "{}".memory_items(id, scope, project_id, tier, content, tags, created_at)
                            VALUES ($1, $2, $3, $4, $5, $6::jsonb, NOW())
                            "#,
                            schema
                        ),
                        &[&id_uuid, &scope, &project_id, &tier.as_str(), &content, &tags_pg],
                    )
                    .await?;
                id
            }
            crate::config::StorageBackend::Sqlite => {
                let db_path = match scope {
                    "global" => crate::paths::memory_db_file()?,
                    _ => crate::paths::project_memory_db_file_for_cwd()?,
                };
                crate::paths::ensure_dir(db_path.parent().unwrap_or_else(|| std::path::Path::new(".")))?;

                let content_s = content.to_string();
                let tags_s = tags.clone();
                tokio::task::spawn_blocking(move || -> Result<String> {
                    let conn = crate::memory::open_db(&db_path)?;
                    crate::memory::add_item(&conn, tier, &content_s, &tags_s)
                })
                .await??
            }
        };

        if embed && config.vectordb.enabled && config.memory.embed_to_vectordb {
            let mut cfg = config.vectordb.clone();
            cfg.collection = config.memory.vectordb_collection.clone();
            cfg.top_k = config.memory.vectordb_top_k;
            let vdb = crate::vectordb::VectorDb::new(cfg, crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone()));
            let payload = serde_json::json!({
                "source": "memory",
                "scope": scope,
                "tier": tier.as_str(),
                "id": id,
                "tags": tags,
                "text": content
            });
            let text = payload["text"].as_str().unwrap_or("").to_string();
            let _ = vdb.upsert_payload(&text, payload).await;
        }

        Ok(format!("Stored memory item: {} (tier={}, scope={})", id, tier.as_str(), scope))
    }
}
