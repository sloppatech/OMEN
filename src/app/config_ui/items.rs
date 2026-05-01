use crate::app::App;
use crate::app_core::state::config_editor::{ConfigFieldId, ConfigItem, ConfigItemKind};

impl App {
    pub(crate) fn config_items(&self) -> Vec<ConfigItem> {
        let backend = match self.config.storage.backend {
            crate::config::StorageBackend::Sqlite => "sqlite",
            crate::config::StorageBackend::Postgres => "postgres",
        };

        let sqlite_path = self
            .config
            .storage
            .sqlite
            .path
            .as_deref()
            .unwrap_or("(default)");

        let pg_url = self.config.storage.postgres.url.as_deref().unwrap_or("");

        let allowed_cmds = if self.config.security.allowed_commands.is_empty() {
            String::new()
        } else {
            self.config.security.allowed_commands.join(", ")
        };

        let web_lang = self.config.web.language.as_deref().unwrap_or("(default)");

        macro_rules! hdr {
            ($s:expr) => {
                ConfigItem {
                    key: $s.into(),
                    value: String::new(),
                    kind: ConfigItemKind::Header,
                }
            };
        }

        let mut items = vec![
            hdr!("── LLM ──────────────────────────────"),
            ConfigItem {
                key: "llm.model".into(),
                value: self.config.llm.model.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmModel),
            },
            ConfigItem {
                key: "llm.host".into(),
                value: self.config.llm.host.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmHost),
            },
            ConfigItem {
                key: "llm.port".into(),
                value: self.config.llm.port.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmPort),
            },
            ConfigItem {
                key: "llm.provider".into(),
                value: match self.config.llm.provider {
                    crate::config::LlmProviderType::LmStudio => "lmstudio".into(),
                    crate::config::LlmProviderType::Vllm => "vllm".into(),
                    crate::config::LlmProviderType::Hosted => "hosted".into(),
                },
                kind: ConfigItemKind::Field(ConfigFieldId::LlmProvider),
            },
            ConfigItem {
                key: "llm.temperature".into(),
                value: format!("{:.3}", self.config.llm.temperature),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmTemperature),
            },
            ConfigItem {
                key: "llm.reasoning_mode".into(),
                value: format!(
                    "[{}]",
                    if self.config.llm.reasoning_mode {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmReasoning),
            },
            ConfigItem {
                key: "llm.context_length".into(),
                value: self.config.llm.context_length.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmContextLength),
            },
            ConfigItem {
                key: "llm.context_safety_margin".into(),
                value: self.config.llm.context_safety_margin.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmContextMargin),
            },
            ConfigItem {
                key: "llm.context_keep_last_messages".into(),
                value: self.config.llm.context_keep_last_messages.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmContextKeepLast),
            },
            ConfigItem {
                key: "llm.context_summarize".into(),
                value: format!(
                    "[{}]",
                    if self.config.llm.context_summarize {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmContextSummarize),
            },
            ConfigItem {
                key: "llm.kv_cache_offload".into(),
                value: format!(
                    "[{}]",
                    if self.config.llm.kv_cache_offload {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::LlmKvCacheOffload),
            },
        ];

        items.push(hdr!("── Auxiliary Hosts ──────────────────"));
        for (i, host) in self.config.llm.aux_hosts.iter().enumerate() {
            let label = host.label.as_deref().unwrap_or("host");
            items.push(ConfigItem {
                key: format!("  [{}] host", i),
                value: host.host.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::AuxHostHost(i)),
            });
            items.push(ConfigItem {
                key: format!("  [{}] port", i),
                value: host.port.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::AuxHostPort(i)),
            });
            items.push(ConfigItem {
                key: format!("  [{}] model", i),
                value: host.model.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::AuxHostModel(i)),
            });
            items.push(ConfigItem {
                key: format!("  [{}] label", i),
                value: label.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::AuxHostLabel(i)),
            });
            items.push(ConfigItem {
                key: format!("  [{}] [ remove ]", i),
                value: String::new(),
                kind: ConfigItemKind::Field(ConfigFieldId::AuxHostRemove(i)),
            });
        }
        items.push(ConfigItem {
            key: "  [ + add aux host ]".into(),
            value: String::new(),
            kind: ConfigItemKind::Field(ConfigFieldId::AuxHostAdd),
        });

        items.extend(vec![
            hdr!("── Storage ──────────────────────────"),
            ConfigItem {
                key: "storage.backend".into(),
                value: backend.into(),
                kind: ConfigItemKind::Field(ConfigFieldId::StorageBackend),
            },
            ConfigItem {
                key: "storage.sqlite.path".into(),
                value: sqlite_path.into(),
                kind: ConfigItemKind::Field(ConfigFieldId::StorageSqlitePath),
            },
            ConfigItem {
                key: "storage.postgres.url".into(),
                value: pg_url.into(),
                kind: ConfigItemKind::Field(ConfigFieldId::StoragePostgresUrl),
            },
            ConfigItem {
                key: "storage.postgres.schema".into(),
                value: self.config.storage.postgres.schema.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::StoragePostgresSchema),
            },
            ConfigItem {
                key: "storage.postgres.connect_timeout_ms".into(),
                value: self.config.storage.postgres.connect_timeout_ms.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::StoragePostgresTimeout),
            },
            hdr!("── UI ───────────────────────────────"),
            ConfigItem {
                key: "ui.show_tree".into(),
                value: format!("[{}]", if self.config.ui.show_tree { "X" } else { " " }),
                kind: ConfigItemKind::Field(ConfigFieldId::UiShowTree),
            },
            ConfigItem {
                key: "ui.show_artifacts".into(),
                value: format!(
                    "[{}]",
                    if self.config.ui.show_artifacts {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::UiShowArtifacts),
            },
            ConfigItem {
                key: "ui.show_terminal".into(),
                value: format!(
                    "[{}]",
                    if self.config.ui.show_terminal {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::UiShowTerminal),
            },
            ConfigItem {
                key: "ui.show_debug".into(),
                value: format!("[{}]", if self.config.ui.show_debug { "X" } else { " " }),
                kind: ConfigItemKind::Field(ConfigFieldId::UiShowDebug),
            },
            ConfigItem {
                key: "ui.show_host".into(),
                value: format!("[{}]", if self.config.ui.show_host { "X" } else { " " }),
                kind: ConfigItemKind::Field(ConfigFieldId::UiShowHost),
            },
            ConfigItem {
                key: "ui.theme".into(),
                value: self.config.ui.theme.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::UiTheme),
            },
            ConfigItem {
                key: "ui.log_level".into(),
                value: self.config.ui.log_level.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::UiLogLevel),
            },
            hdr!("── Security ─────────────────────────"),
            ConfigItem {
                key: "security.require_confirmation".into(),
                value: format!(
                    "[{}]",
                    if self.config.security.require_confirmation {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::SecurityRequireConfirm),
            },
            ConfigItem {
                key: "security.restrict_to_cwd".into(),
                value: format!(
                    "[{}]",
                    if self.config.security.restrict_to_cwd {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::SecurityRestrictCwd),
            },
            ConfigItem {
                key: "security.allowed_commands".into(),
                value: allowed_cmds,
                kind: ConfigItemKind::Field(ConfigFieldId::SecurityAllowedCommands),
            },
            hdr!("── VectorDB ─────────────────────────"),
            ConfigItem {
                key: "vectordb.enabled".into(),
                value: format!(
                    "[{}]",
                    if self.config.vectordb.enabled {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorEnabled),
            },
            ConfigItem {
                key: "vectordb.qdrant_url".into(),
                value: self.config.vectordb.qdrant_url.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorQdrantUrl),
            },
            ConfigItem {
                key: "vectordb.collection".into(),
                value: self.config.vectordb.collection.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorCollection),
            },
            ConfigItem {
                key: "vectordb.embedding_model".into(),
                value: self.config.vectordb.embedding_model.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorEmbeddingModel),
            },
            ConfigItem {
                key: "vectordb.embedding_context_length".into(),
                value: self.config.vectordb.embedding_context_length.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorEmbeddingContextLength),
            },
            ConfigItem {
                key: "vectordb.top_k".into(),
                value: self.config.vectordb.top_k.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorTopK),
            },
            ConfigItem {
                key: "vectordb.query_timeout_ms".into(),
                value: self.config.vectordb.query_timeout_ms.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::VectorQueryTimeout),
            },
            hdr!("── Web Research ─────────────────────"),
            ConfigItem {
                key: "web.enabled".into(),
                value: format!("[{}]", if self.config.web.enabled { "X" } else { " " }),
                kind: ConfigItemKind::Field(ConfigFieldId::WebEnabled),
            },
            ConfigItem {
                key: "web.searxng_url".into(),
                value: self.config.web.searxng_url.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::WebSearxngUrl),
            },
            ConfigItem {
                key: "web.timeout_ms".into(),
                value: self.config.web.timeout_ms.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::WebTimeout),
            },
            ConfigItem {
                key: "web.min_interval_ms".into(),
                value: self.config.web.min_interval_ms.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::WebMinInterval),
            },
            ConfigItem {
                key: "web.cache_ttl_ms".into(),
                value: self.config.web.cache_ttl_ms.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::WebCacheTtl),
            },
            ConfigItem {
                key: "web.max_results".into(),
                value: self.config.web.max_results.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::WebMaxResults),
            },
            ConfigItem {
                key: "web.language".into(),
                value: web_lang.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::WebLanguage),
            },
            hdr!("── Docs Ingest ──────────────────────"),
            ConfigItem {
                key: "docs.embed_to_vectordb".into(),
                value: format!(
                    "[{}]",
                    if self.config.docs.embed_to_vectordb {
                        "X"
                    } else {
                        " "
                    }
                ),
                kind: ConfigItemKind::Field(ConfigFieldId::DocsEmbedToVectorDb),
            },
            ConfigItem {
                key: "docs.vectordb_collection".into(),
                value: self.config.docs.vectordb_collection.clone(),
                kind: ConfigItemKind::Field(ConfigFieldId::DocsVectorCollection),
            },
            ConfigItem {
                key: "docs.vectordb_top_k".into(),
                value: self.config.docs.vectordb_top_k.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::DocsVectorTopK),
            },
            ConfigItem {
                key: "docs.chunk_chars".into(),
                value: self.config.docs.chunk_chars.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::DocsChunkChars),
            },
            ConfigItem {
                key: "docs.min_embed_length".into(),
                value: self.config.docs.min_embed_length.to_string(),
                kind: ConfigItemKind::Field(ConfigFieldId::DocsMinEmbedLength),
            },
        ]);

        items
    }
}
