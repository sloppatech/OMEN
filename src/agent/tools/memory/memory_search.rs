pub struct MemorySearchTool;
#[async_trait]
impl Tool for MemorySearchTool {
    fn name(&self) -> &str { "memory_search" }
    fn description(&self) -> &str { "Search memory items (text and/or semantic). Can search global, project, or both scopes and filter by tier." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search query." },
                "scope": { "type": "string", "description": "Search scope: 'project', 'global', or 'both' (default 'both')." },
                "tiers": { "type": "array", "items": { "type": "string" }, "description": "Optional tiers filter (working/episodic/factual)." },
                "mode": { "type": "string", "description": "Search mode: 'text', 'semantic', or 'hybrid' (default 'hybrid')." },
                "max_results": { "type": "integer", "description": "Maximum results (default 8)." }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.memory.enabled {
            return Ok("Memory is disabled (memory.enabled=false).".to_string());
        }

        let query = args["query"].as_str().ok_or_else(|| anyhow::anyhow!("Missing query"))?.trim().to_string();
        if query.is_empty() {
            return Err(anyhow::anyhow!("query must not be empty"));
        }

        let scope = args["scope"].as_str().unwrap_or("both").to_string();
        let mode = args["mode"].as_str().unwrap_or("hybrid").to_string();
        let max_results = args["max_results"].as_u64().unwrap_or(8).clamp(1, 25) as usize;

        let mut tiers: Vec<crate::memory::MemoryTier> = args["tiers"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .filter_map(crate::memory::MemoryTier::parse)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| vec![crate::memory::MemoryTier::Factual, crate::memory::MemoryTier::Episodic]);
        if tiers.is_empty() {
            tiers = vec![crate::memory::MemoryTier::Working, crate::memory::MemoryTier::Episodic, crate::memory::MemoryTier::Factual];
        }

        let want_project = scope == "both" || scope == "project";
        let want_global = scope == "both" || scope == "global";

        let text_lines: Vec<String> = if mode == "semantic" {
            Vec::new()
        } else {
            match config.storage.backend {
                crate::config::StorageBackend::Postgres => {
                    let (client, schema) = pg_connect(config).await?;
                    let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                    let tiers_s: Vec<String> = tiers.iter().map(|t| t.as_str().to_string()).collect();
                    let mut out = Vec::new();

                    if want_project {
                        let rows = client
                            .query(
                                &format!(
                                    r#"
                                    SELECT id::text, tier, content
                                    FROM "{}".memory_items
                                    WHERE scope='project' AND project_id=$1
                                      AND tier = ANY($2)
                                      AND to_tsvector('simple', content || ' ' || coalesce(tags::text,'')) @@ plainto_tsquery('simple', $3)
                                    ORDER BY created_at DESC
                                    LIMIT $4
                                    "#,
                                    schema
                                ),
                                &[&proj, &tiers_s, &query, &(max_results as i64)],
                            )
                            .await
                            .unwrap_or_default();
                        for row in rows {
                            let id: String = row.get(0);
                            let tier: String = row.get(1);
                            let content: String = row.get(2);
                            let mut snippet = content.trim().replace('\n', " ");
                            if snippet.len() > 240 {
                                snippet.truncate(240);
                                snippet.push_str("…");
                            }
                            out.push(format!("- [{}] {}: {}", tier, id, snippet));
                        }
                    }
                    if want_global {
                        let rows = client
                            .query(
                                &format!(
                                    r#"
                                    SELECT id::text, tier, content
                                    FROM "{}".memory_items
                                    WHERE scope='global' AND project_id=''
                                      AND tier = ANY($1)
                                      AND to_tsvector('simple', content || ' ' || coalesce(tags::text,'')) @@ plainto_tsquery('simple', $2)
                                    ORDER BY created_at DESC
                                    LIMIT $3
                                    "#,
                                    schema
                                ),
                                &[&tiers_s, &query, &(max_results as i64)],
                            )
                            .await
                            .unwrap_or_default();
                        for row in rows {
                            let id: String = row.get(0);
                            let tier: String = row.get(1);
                            let content: String = row.get(2);
                            let mut snippet = content.trim().replace('\n', " ");
                            if snippet.len() > 240 {
                                snippet.truncate(240);
                                snippet.push_str("…");
                            }
                            out.push(format!("- [{}] {}: {}", tier, id, snippet));
                        }
                    }
                    out
                }
                crate::config::StorageBackend::Sqlite => {
                    let query_for_sql = query.clone();
                    let tiers_for_sql = tiers.clone();
                    tokio::task::spawn_blocking(move || -> Result<Vec<String>> {
                        let mut out = Vec::new();
                        if want_project {
                            let db = crate::paths::project_memory_db_file_for_cwd()?;
                            crate::paths::ensure_dir(db.parent().unwrap_or_else(|| std::path::Path::new(".")))?;
                            let conn = crate::memory::open_db(&db)?;
                            for h in crate::memory::search_text(&conn, &query_for_sql, &tiers_for_sql, max_results)? {
                                let mut snippet = h.content.trim().replace('\n', " ");
                                if snippet.len() > 240 {
                                    snippet.truncate(240);
                                    snippet.push_str("…");
                                }
                                out.push(format!("- [{}] {}: {}", h.tier.as_str(), h.id, snippet));
                            }
                        }
                        if want_global {
                            let db = crate::paths::memory_db_file()?;
                            let conn = crate::memory::open_db(&db)?;
                            for h in crate::memory::search_text(&conn, &query_for_sql, &tiers_for_sql, max_results)? {
                                let mut snippet = h.content.trim().replace('\n', " ");
                                if snippet.len() > 240 {
                                    snippet.truncate(240);
                                    snippet.push_str("…");
                                }
                                out.push(format!("- [{}] {}: {}", h.tier.as_str(), h.id, snippet));
                            }
                        }
                        Ok(out)
                    })
                    .await??
                }
            }
        };

        let sem_hits = if mode == "text" || !config.vectordb.enabled || !config.memory.embed_to_vectordb {
            Vec::new()
        } else {
            let mut cfg = config.vectordb.clone();
            cfg.collection = config.memory.vectordb_collection.clone();
            cfg.top_k = max_results;
            let vdb = crate::vectordb::VectorDb::new(cfg, crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone()));
            let mut must = vec![serde_json::json!({"key":"source","match":{"value":"memory"}})];
            if scope == "global" {
                must.push(serde_json::json!({"key":"scope","match":{"value":"global"}}));
            } else if scope == "project" {
                must.push(serde_json::json!({"key":"scope","match":{"value":"project"}}));
            }
            let filter = serde_json::json!({ "must": must });
            let hits = vdb.search_generic(&query, max_results, Some(filter)).await?;
            let allowed: std::collections::HashSet<&'static str> = tiers.iter().map(|t| t.as_str()).collect();
            hits.into_iter()
                .filter(|h| {
                    h.payload
                        .get("tier")
                        .and_then(|v| v.as_str())
                        .map(|t| allowed.contains(t))
                        .unwrap_or(false)
                })
                .collect()
        };

        if text_lines.is_empty() && sem_hits.is_empty() {
            return Ok("No memory hits.".to_string());
        }

        let mut out = String::new();
        out.push_str(&format!("Memory hits for: {}\n\n", query));

        let mut seen = std::collections::HashSet::new();
        for line in text_lines.into_iter().take(max_results) {
            // best-effort id extraction for de-duping semantic hits
            if let Some(id) = line.split_whitespace().nth(1) {
                seen.insert(id.trim_end_matches(':').to_string());
            }
            out.push_str(&format!("{}\n", line));
        }

        for (i, h) in sem_hits.iter().enumerate() {
            let id = h.payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if !id.is_empty() && seen.contains(id) {
                continue;
            }
            let tier = h.payload.get("tier").and_then(|v| v.as_str()).unwrap_or("?");
            let scope = h.payload.get("scope").and_then(|v| v.as_str()).unwrap_or("?");
            let mut snippet = h.text.trim().replace('\n', " ");
            if snippet.len() > 240 {
                snippet.truncate(240);
                snippet.push_str("…");
            }
            out.push_str(&format!(
                "- [semantic {}:{} {:.3}] {} {}\n",
                scope,
                tier,
                h.score,
                id,
                snippet
            ));
            if i + 1 >= max_results {
                break;
            }
        }

        Ok(out)
    }
}
