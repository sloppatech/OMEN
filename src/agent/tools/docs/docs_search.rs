pub struct DocsSearchTool;
#[async_trait]
impl Tool for DocsSearchTool {
    fn name(&self) -> &str { "docs_search" }
    fn description(&self) -> &str {
        "Search Rust documentation stored in OMEN docs databases (global std/ratatui + per-project)."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search query (FTS query if available)." },
                "scope": { "type": "string", "description": "Search scope: 'project', 'global', or 'both'. Defaults to 'both'." },
                "max_results": { "type": "integer", "description": "Maximum results to return (default 10)." },
                "crate": { "type": "string", "description": "Optional filter by crate label, e.g. 'module_summaries'." },
                "corpus": { "type": "string", "description": "Optional convenience alias. Use 'module_summaries' to search only the module-summary corpus." }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        let query = args["query"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing query"))?
            .trim()
            .to_string();
        if query.is_empty() {
            return Err(anyhow::anyhow!("query must not be empty"));
        }

        let scope = args["scope"].as_str().unwrap_or("both").to_string();
        let max_results = args["max_results"].as_u64().unwrap_or(10).clamp(1, 50) as usize;
        let corpus = args["corpus"].as_str().unwrap_or("default").to_ascii_lowercase();
        let crate_filter = args["crate"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| {
                if corpus == "module_summaries" {
                    Some("module_summaries".to_string())
                } else {
                    None
                }
            });
        let hits: Vec<crate::docs::DocHit> = match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                let limit_i64 = max_results as i64;
                let want_project = scope == "both" || scope == "project";
                let want_global = scope == "both" || scope == "global";

                let mut out = Vec::new();
                if want_project {
                    let rows = if let Some(krate) = crate_filter.as_ref() {
                        let sql = format!(
                            r#"
                            SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) AS snippet
                            FROM "{}".docs_items
                            WHERE scope='project' AND project_id=$1
                              AND to_tsvector('simple', coalesce(path,'') || ' ' || coalesce(signature,'') || ' ' || coalesce(docs,'')) @@ plainto_tsquery('simple', $2)
                              AND crate=$3
                            ORDER BY updated_at DESC
                            LIMIT $4
                            "#,
                            schema
                        );
                        let params: [&(dyn tokio_postgres::types::ToSql + Sync); 4] =
                            [&proj, &query, krate, &limit_i64];
                        client.query(&sql, &params).await.unwrap_or_default()
                    } else {
                        let sql = format!(
                            r#"
                            SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) AS snippet
                            FROM "{}".docs_items
                            WHERE scope='project' AND project_id=$1
                              AND to_tsvector('simple', coalesce(path,'') || ' ' || coalesce(signature,'') || ' ' || coalesce(docs,'')) @@ plainto_tsquery('simple', $2)
                            ORDER BY updated_at DESC
                            LIMIT $3
                            "#,
                            schema
                        );
                        let params: [&(dyn tokio_postgres::types::ToSql + Sync); 3] =
                            [&proj, &query, &limit_i64];
                        client.query(&sql, &params).await.unwrap_or_default()
                    };
                    for row in rows {
                        out.push(crate::docs::DocHit {
                            scope: crate::docs::DocScope::Project,
                            krate: row.get::<_, String>(0),
                            path: row.get::<_, String>(1),
                            signature: row.get::<_, Option<String>>(2),
                            snippet: row.get::<_, Option<String>>(3),
                        });
                    }
                }
                if want_global {
                    let rows = if let Some(krate) = crate_filter.as_ref() {
                        let sql = format!(
                            r#"
                            SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) AS snippet
                            FROM "{}".docs_items
                            WHERE scope='global'
                              AND to_tsvector('simple', coalesce(path,'') || ' ' || coalesce(signature,'') || ' ' || coalesce(docs,'')) @@ plainto_tsquery('simple', $1)
                              AND crate=$2
                            ORDER BY updated_at DESC
                            LIMIT $3
                            "#,
                            schema
                        );
                        let params: [&(dyn tokio_postgres::types::ToSql + Sync); 3] =
                            [&query, krate, &limit_i64];
                        client.query(&sql, &params).await.unwrap_or_default()
                    } else {
                        let sql = format!(
                            r#"
                            SELECT crate, path, signature, substr(coalesce(docs,''), 1, 240) AS snippet
                            FROM "{}".docs_items
                            WHERE scope='global'
                              AND to_tsvector('simple', coalesce(path,'') || ' ' || coalesce(signature,'') || ' ' || coalesce(docs,'')) @@ plainto_tsquery('simple', $1)
                            ORDER BY updated_at DESC
                            LIMIT $2
                            "#,
                            schema
                        );
                        let params: [&(dyn tokio_postgres::types::ToSql + Sync); 2] =
                            [&query, &limit_i64];
                        client.query(&sql, &params).await.unwrap_or_default()
                    };
                    for row in rows {
                        out.push(crate::docs::DocHit {
                            scope: crate::docs::DocScope::Global,
                            krate: row.get::<_, String>(0),
                            path: row.get::<_, String>(1),
                            signature: row.get::<_, Option<String>>(2),
                            snippet: row.get::<_, Option<String>>(3),
                        });
                    }
                }
                out
            }
            crate::config::StorageBackend::Sqlite => {
                let global_db = crate::paths::docs_db_file()?;
                let project_db = crate::paths::project_docs_db_file_for_cwd()?;
                crate::paths::ensure_dir(project_db.parent().unwrap_or_else(|| std::path::Path::new(".")))?;

                let query_for_db = query.clone();
                let scope_for_db = scope.clone();
                tokio::task::spawn_blocking(move || -> Result<Vec<crate::docs::DocHit>> {
                    let mut out = Vec::new();
                    let want_project = scope_for_db == "both" || scope_for_db == "project";
                    let want_global = scope_for_db == "both" || scope_for_db == "global";

                    if want_project {
                        let conn = crate::docs::open_project_db(&project_db)?;
                        out.extend(crate::docs::search(
                            &conn,
                            crate::docs::DocScope::Project,
                            &query_for_db,
                            max_results,
                            crate_filter.as_deref(),
                        )?);
                    }
                    if want_global {
                        let conn = crate::docs::open_global_db(&global_db)?;
                        out.extend(crate::docs::search(
                            &conn,
                            crate::docs::DocScope::Global,
                            &query_for_db,
                            max_results,
                            crate_filter.as_deref(),
                        )?);
                    }
                    Ok(out)
                })
                .await??
            }
        };

        if hits.is_empty() {
            return Ok("No docs hits (docs DB may be empty, or the selected corpus has not been ingested yet).".to_string());
        }

        let mut seen = std::collections::HashSet::new();
        let mut out = String::new();
        out.push_str(&format!("Docs hits for: {}\n\n", query));
        for hit in hits.into_iter() {
            let key = format!("{}::{}", hit.krate, hit.path);
            if !seen.insert(key) {
                continue;
            }
            let scope = match hit.scope {
                crate::docs::DocScope::Global => "global",
                crate::docs::DocScope::Project => "project",
            };
            out.push_str(&format!("- [{}] {} :: {}\n", scope, hit.krate, hit.path));
            if let Some(sig) = hit.signature.as_deref() {
                if !sig.trim().is_empty() {
                    out.push_str(&format!("  sig: {}\n", sig.trim()));
                }
            }
            if let Some(sn) = hit.snippet.as_deref() {
                let s = sn.trim();
                if !s.is_empty() {
                    out.push_str(&format!("  docs: {}{}\n", s, if s.len() >= 240 { "…" } else { "" }));
                }
            }
        }

        Ok(out)
    }
}
