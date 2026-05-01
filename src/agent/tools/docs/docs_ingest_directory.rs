pub struct DocsIngestDirectoryTool {
    pub event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
}

#[async_trait]
impl Tool for DocsIngestDirectoryTool {
    fn name(&self) -> &str { "docs_ingest_directory" }
    fn description(&self) -> &str {
        "Ingest a directory (or a single file) of documentation into OMEN docs DB (SQLite/Postgres) and optionally embed into Qdrant for semantic retrieval."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "root": { "type": "string", "description": "Directory (recursive) or file path to ingest." },
                "crate": { "type": "string", "description": "Crate label / namespace to store under (e.g. 'fpc', 'lazarus', or 'module_summaries'). Required unless `corpus=module_summaries`, where it defaults to `module_summaries`." },
                "scope": { "type": "string", "description": "Target DB scope: 'global' or 'project' (default 'global')." },
                "format": { "type": "string", "description": "Input format: 'auto', 'html', 'markdown', or 'text' (default 'auto')." },
                "corpus": { "type": "string", "description": "Ingestion corpus: 'default' (default) or 'module_summaries'. The module_summaries corpus ingests only `DOCUMENTATION/**/_module_summary.md` and `_crate_summary.md`." },
                "embed": { "type": "boolean", "description": "If true, also embed into Qdrant docs collection (requires docs.embed_to_vectordb=true and vectordb.enabled=true)." },
                "max_files": { "type": "integer", "description": "Optional cap on number of files ingested (useful for testing)." }
            },
            "required": ["root"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        use crate::app_core::events::{AppEvent, SystemEvent};
        use crate::docs::ingest_directory::{DocsIngestProgressMsg, IngestDirectoryOptions, IngestFormat, IngestScope};

        let root_str = args["root"].as_str().ok_or_else(|| anyhow::anyhow!("Missing root"))?;
        let root = validate_path(root_str, security)?;

        let corpus = crate::docs::ingest_directory::IngestCorpus::from_str(
            args["corpus"].as_str().unwrap_or("default")
        );
        let krate = args["crate"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| corpus.default_krate().map(ToOwned::to_owned))
            .ok_or_else(|| anyhow::anyhow!("Missing crate (or set corpus=module_summaries)"))?;
        if krate.is_empty() {
            return Err(anyhow::anyhow!("crate must not be empty"));
        }

        let scope = args["scope"].as_str().unwrap_or("global");
        let format = args["format"].as_str().unwrap_or("auto");
        let embed = args["embed"].as_bool().unwrap_or(false);
        let max_files = args["max_files"].as_u64().map(|v| v as usize);

        // Set up progress channel and event-bus forwarder task
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<DocsIngestProgressMsg>();
        let bus = self.event_bus.clone();
        tokio::spawn(async move {
            let mut total_announced = false;
            while let Some(msg) = rx.recv().await {
                if let Some(ref bus) = bus {
                    if !total_announced && msg.files_done == 0 {
                        total_announced = true;
                        let _ = bus.publish(AppEvent::System(SystemEvent::DocsIngestStarted {
                            total_files: msg.files_total,
                        }));
                    } else {
                        let _ = bus.publish(AppEvent::System(SystemEvent::DocsIngestProgress {
                            files_done: msg.files_done,
                            files_total: msg.files_total,
                            current_file: msg.current_file,
                        }));
                    }
                }
            }
        });

        let opts = IngestDirectoryOptions {
            root,
            scope: IngestScope::from_str(scope),
            krate,
            format: IngestFormat::from_str(format),
            corpus,
            embed,
            max_files,
            max_bytes_per_file: 2_000_000,
            progress_tx: Some(tx),
        };

        let result = crate::docs::ingest_directory::ingest_directory(config, opts).await;

        match result {
            Ok(report) => {
                let embed_diag = if report.embed_requested {
                    format!(
                        " embed_enabled={} qdrant_healthy={:?} embedded_attempted={} ok={} err={} skipped_short={}{}{}",
                        report.embed_enabled,
                        report.qdrant_healthy,
                        report.embedded_chunks_attempted,
                        report.embedded_chunks_succeeded,
                        report.embedded_chunks_failed,
                        report.embedded_chunks_skipped_short,
                        report
                            .embed_skipped_reason
                            .as_deref()
                            .map(|s| format!(" reason=\"{}\"", s))
                            .unwrap_or_default(),
                        report
                            .first_embed_error
                            .as_deref()
                            .map(|e| format!(" first_error=\"{}\"", e))
                            .unwrap_or_default()
                    )
                } else {
                    String::new()
                };
                let result_str = format!(
                    "Ingested docs: files_seen={}, files_ingested={}, docs_items={}, skipped_too_large={}{}",
                    report.files_seen,
                    report.files_ingested,
                    report.docs_items_upserted,
                    report.skipped_too_large,
                    embed_diag
                );
                if let Some(ref bus) = self.event_bus {
                    let _ = bus.publish(AppEvent::System(SystemEvent::DocsIngestCompleted {
                        result: result_str.clone(),
                    }));
                }
                Ok(result_str)
            }
            Err(e) => {
                let error_str = e.to_string();
                if let Some(ref bus) = self.event_bus {
                    let _ = bus.publish(AppEvent::System(SystemEvent::DocsIngestFailed {
                        error: error_str.clone(),
                    }));
                }
                Err(e)
            }
        }
    }
}
