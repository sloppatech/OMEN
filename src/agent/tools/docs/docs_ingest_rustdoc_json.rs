pub struct DocsIngestRustdocJsonTool;
#[async_trait]
impl Tool for DocsIngestRustdocJsonTool {
    fn name(&self) -> &str { "docs_ingest_rustdoc_json" }
    fn description(&self) -> &str {
        "Ingest a rustdoc JSON file into the docs databases (global/project) and optionally embed into Qdrant for hybrid retrieval."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path to rustdoc JSON file." },
                "scope": { "type": "string", "description": "Target DB: 'global' or 'project' (default 'global')." },
                "crate": { "type": "string", "description": "Override crate name. If omitted, tries to infer from JSON." },
                "embed": { "type": "boolean", "description": "If true, also embed docs chunks into Qdrant docs collection (requires docs.embed_to_vectordb=true and vectordb.enabled=true)." },
                "max_items": { "type": "integer", "description": "Optional cap on ingested items for testing." }
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().ok_or_else(|| anyhow::anyhow!("Missing path"))?;
        let path = validate_path(path_str, security)?;
        let scope = args["scope"].as_str().unwrap_or("global");
        let embed = args["embed"].as_bool().unwrap_or(false);
        let max_items = args["max_items"].as_u64().map(|v| v as usize);
        let crate_override = args["crate"].as_str().map(|s| s.to_string());

        let json = std::fs::read_to_string(&path)?;
        let parsed: rustdoc_types::Crate = serde_json::from_str(&json)?;
        let rust_version = parsed.crate_version.clone();

        let krate = crate_override.unwrap_or_else(|| "unknown_crate".to_string());
        if krate == "unknown_crate" {
            append_error_log(&format!(
                "[docs_ingest_rustdoc_json] crate name missing; please pass args.crate explicitly. file={}",
                path.display()
            ));
        }

        // Collect items
        let mut entries: Vec<(String, String, Option<String>, Option<String>)> = Vec::new(); // (path, kind, signature, docs)
        for (id, item) in parsed.index.iter() {
            let Some(name) = item.name.as_deref() else { continue };
            let summary = parsed.paths.get(id);
            let kind = summary
                .map(|s| format!("{:?}", s.kind))
                .unwrap_or_else(|| format!("{:?}", item.inner));
            let path = if let Some(s) = summary {
                let mut parts = s.path.clone();
                parts.push(name.to_string());
                parts.join("::")
            } else {
                name.to_string()
            };
            let docs = item.docs.clone();
            let sig = Some(format!("{} {}", kind, name));
            if docs.as_deref().unwrap_or("").trim().is_empty() {
                continue;
            }
            entries.push((path, kind, sig, docs));
        }
        if let Some(cap) = max_items {
            if entries.len() > cap {
                entries.truncate(cap);
            }
        }

        let scope_label = if scope == "project" { "project" } else { "global" };
        let chunk_chars = config.docs.chunk_chars.max(200).min(10_000);

        // Prepare vector DB client if enabled
        let vdb = if embed && config.vectordb.enabled && config.docs.embed_to_vectordb {
            let mut cfg = config.vectordb.clone();
            cfg.collection = config.docs.vectordb_collection.clone();
            cfg.top_k = config.docs.vectordb_top_k;
            Some(crate::vectordb::VectorDb::new(cfg, crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone())))
        } else {
            None
        };

        let inserted: usize = match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let proj = crate::paths::project_id_for_cwd().unwrap_or_else(|_| "unknown".into());
                let project_id = if scope_label == "project" { proj.as_str() } else { "" };

                let stmt = client
                    .prepare(
                        &format!(
                            r#"
                            INSERT INTO "{}".docs_items(scope, project_id, crate, path, signature, docs, url, updated_at)
                            VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
                            ON CONFLICT(scope, project_id, crate, path) DO UPDATE SET
                                signature=EXCLUDED.signature,
                                docs=EXCLUDED.docs,
                                url=EXCLUDED.url,
                                updated_at=NOW()
                            "#,
                            schema
                        ),
                    )
                    .await?;

                let mut n = 0usize;
                for (p, _kind, sig, docs) in entries.iter() {
                    let _ = client
                        .execute(
                            &stmt,
                            &[
                                &scope_label,
                                &project_id,
                                &krate,
                                &p,
                                &sig,
                                &docs,
                                &Option::<String>::None,
                            ],
                        )
                        .await?;
                    n += 1;
                }
                n
            }
            crate::config::StorageBackend::Sqlite => {
                let target_db = match scope {
                    "project" => crate::paths::project_docs_db_file_for_cwd()?,
                    _ => crate::paths::docs_db_file()?,
                };
                crate::paths::ensure_dir(target_db.parent().unwrap_or_else(|| std::path::Path::new(".")))?;

                let target_db_for_sql = target_db.clone();
                let entries_for_sql = entries.clone();
                let krate_for_sql = krate.clone();
                let rust_version_for_sql = rust_version.clone();
                tokio::task::spawn_blocking(move || -> Result<usize> {
                    let conn = crate::docs::open_global_db(&target_db_for_sql)?;
                    let mut n = 0usize;
                    for (p, _kind, sig, docs) in entries_for_sql.iter() {
                        crate::docs::upsert_doc_item(&conn, &krate_for_sql, p, sig.as_deref(), docs.as_deref(), None, rust_version_for_sql.as_deref())?;
                        n += 1;
                    }
                    Ok(n)
                })
                .await??
            }
        };

        // Optional embed to Qdrant
        if let Some(vdb) = vdb {
            let min_embed = config.docs.min_embed_length;
            for (p, kind, sig, docs) in entries.into_iter() {
                let base_text = format!(
                    "{}\n{}\n\n{}",
                    sig.unwrap_or_default(),
                    p,
                    docs.unwrap_or_default()
                );
                // Skip items that carry too little semantic signal to be worth embedding.
                if base_text.len() < min_embed {
                    continue;
                }
                // Chunk on char boundaries (not bytes) to avoid splitting UTF-8 sequences.
                // Each item is already a self-contained doc unit, so we only split if it
                // exceeds chunk_chars.
                let chars: Vec<char> = base_text.chars().collect();
                for (chunk_idx, chunk_chars_slice) in chars.chunks(chunk_chars).enumerate() {
                    let chunk: String = chunk_chars_slice.iter().collect();
                    let stable_id = format!("docs:{}:{}:{}:{}", scope_label, krate, p, chunk_idx);
                    let payload = serde_json::json!({
                        "id": stable_id,
                        "source": "docs",
                        "scope": scope_label,
                        "crate": krate.clone(),
                        "path": p,
                        "kind": kind,
                        "chunk": chunk_idx,
                        "text": chunk
                    });
                    let text = payload["text"].as_str().unwrap_or("").to_string();
                    let _ = vdb.upsert_payload(&text, payload).await;
                }
            }
        }

        let dest = match config.storage.backend {
            crate::config::StorageBackend::Postgres => format!("postgres:{}", config.storage.postgres.schema),
            crate::config::StorageBackend::Sqlite => {
                let p = match scope {
                    "project" => crate::paths::project_docs_db_file_for_cwd()?,
                    _ => crate::paths::docs_db_file()?,
                };
                p.display().to_string()
            }
        };
        Ok(format!(
            "Ingested {} items into {} docs store ({}){}",
            inserted,
            scope_label,
            dest,
            if embed { " + attempted Qdrant embeddings" } else { "" }
        ))
    }
}
