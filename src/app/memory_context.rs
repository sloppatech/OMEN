use crate::app::App;
use tokio_postgres::NoTls;

impl App {
    pub(super) async fn build_memory_context(&self, query: &str) -> String {
        if !self.config.memory.enabled {
            return String::new();
        }
        let query = query.trim();
        if query.is_empty() {
            return String::new();
        }

        let max_items = self.config.memory.max_context_items.clamp(1, 12);
        let tiers = vec![
            crate::memory::MemoryTier::Factual,
            crate::memory::MemoryTier::Episodic,
        ];

        match self.config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let Some(url) = self.config.storage.postgres.url.as_deref() else {
                    return String::new();
                };
                let schema = self.config.storage.postgres.schema.clone();
                let timeout_ms = self.config.storage.postgres.connect_timeout_ms;
                let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                let tiers_s: Vec<String> = tiers.iter().map(|t| t.as_str().to_string()).collect();

                let (client, connection) = match tokio::time::timeout(
                    std::time::Duration::from_millis(timeout_ms),
                    tokio_postgres::connect(url, NoTls),
                )
                .await
                {
                    Ok(Ok(v)) => v,
                    _ => return String::new(),
                };
                tokio::spawn(async move {
                    let _ = connection.await;
                });

                let mut lines: Vec<String> = Vec::new();
                let rows_p = client
                    .query(
                        &format!(
                            r#"
                            SELECT tier, content
                            FROM "{}".memory_items
                            WHERE scope='project' AND project_id=$1
                              AND tier = ANY($2)
                              AND to_tsvector('simple', content || ' ' || coalesce(tags::text,'')) @@ plainto_tsquery('simple', $3)
                            ORDER BY created_at DESC
                            LIMIT $4
                            "#,
                            schema
                        ),
                        &[&proj, &tiers_s, &query, &(max_items as i64)],
                    )
                    .await
                    .unwrap_or_default();
                for row in rows_p {
                    let tier: String = row.get(0);
                    let content: String = row.get(1);
                    let mut snippet = content.trim().replace('\n', " ");
                    if snippet.len() > 240 {
                        snippet.truncate(240);
                        snippet.push_str("…");
                    }
                    lines.push(format!("[{}] {}", tier, snippet));
                }

                let rows_g = client
                    .query(
                        &format!(
                            r#"
                            SELECT tier, content
                            FROM "{}".memory_items
                            WHERE scope='global' AND project_id=''
                              AND tier = ANY($1)
                              AND to_tsvector('simple', content || ' ' || coalesce(tags::text,'')) @@ plainto_tsquery('simple', $2)
                            ORDER BY created_at DESC
                            LIMIT $3
                            "#,
                            schema
                        ),
                        &[&tiers_s, &query, &(max_items as i64)],
                    )
                    .await
                    .unwrap_or_default();
                for row in rows_g {
                    let tier: String = row.get(0);
                    let content: String = row.get(1);
                    let mut snippet = content.trim().replace('\n', " ");
                    if snippet.len() > 240 {
                        snippet.truncate(240);
                        snippet.push_str("…");
                    }
                    lines.push(format!("[{}] {}", tier, snippet));
                }

                if lines.is_empty() {
                    return String::new();
                }
                let mut out = String::new();
                out.push_str("Relevant memory:\n");
                for (i, l) in lines.into_iter().take(max_items).enumerate() {
                    out.push_str(&format!("{}. {}\n", i + 1, l));
                }
                out
            }
            crate::config::StorageBackend::Sqlite => {
                let q = query.to_string();
                let tiers2 = tiers.clone();
                let text_hits = tokio::task::spawn_blocking(
                    move || -> anyhow::Result<Vec<crate::memory::MemoryItem>> {
                        let mut out = Vec::new();
                        // Project
                        if let Ok(db) = crate::paths::project_memory_db_file_for_cwd() {
                            let _ = crate::paths::ensure_dir(
                                db.parent().unwrap_or_else(|| std::path::Path::new(".")),
                            );
                            if let Ok(conn) = crate::memory::open_db(&db) {
                                if let Ok(h) =
                                    crate::memory::search_text(&conn, &q, &tiers2, max_items)
                                {
                                    out.extend(h);
                                }
                            }
                        }
                        // Global
                        if let Ok(db) = crate::paths::memory_db_file() {
                            if let Ok(conn) = crate::memory::open_db(&db) {
                                if let Ok(h) =
                                    crate::memory::search_text(&conn, &q, &tiers2, max_items)
                                {
                                    out.extend(h);
                                }
                            }
                        }
                        Ok(out)
                    },
                )
                .await
                .ok()
                .and_then(|r| r.ok())
                .unwrap_or_default();

                if text_hits.is_empty() {
                    return String::new();
                }

                let mut out = String::new();
                out.push_str("Relevant memory:\n");
                for (i, h) in text_hits.into_iter().take(max_items).enumerate() {
                    let mut snippet = h.content.trim().replace('\n', " ");
                    if snippet.len() > 240 {
                        snippet.truncate(240);
                        snippet.push_str("…");
                    }
                    out.push_str(&format!("{}. [{}] {}\n", i + 1, h.tier.as_str(), snippet));
                }
                out
            }
        }
    }
}
