pub struct ImpactAnalyzeTool;

#[async_trait]
impl Tool for ImpactAnalyzeTool {
    fn name(&self) -> &str { "impact_analyze" }

    fn description(&self) -> &str {
        "Graph-based impact analysis over GraphStore. Expands from seed files/symbols using bounded BFS and explains why each node was included."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "files": { "type": "array", "items": { "type": "string" }, "description": "Seed file paths (relative to graph root, e.g. 'src/app.rs')." },
                "symbols": {
                    "type": "array",
                    "description": "Seed symbols as objects: {file,name,line,kind}. kind is optional; line is required for disambiguation.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "file": { "type": "string" },
                            "name": { "type": "string" },
                            "line": { "type": "integer" },
                            "kind": { "type": "string" }
                        },
                        "required": ["file","name","line"]
                    }
                },
                "max_depth": { "type": "integer", "description": "Max BFS depth (default 2)." },
                "max_nodes": { "type": "integer", "description": "Max nodes returned (default 200)." }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        use crate::graphstore::{GraphStore, NodeRef};

        let files: Vec<String> = args["files"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let symbols: Vec<(String, String, i64, String)> = args["symbols"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| {
                        let file = v.get("file")?.as_str()?.to_string();
                        let name = v.get("name")?.as_str()?.to_string();
                        let line = v.get("line")?.as_i64()?;
                        let kind = v.get("kind").and_then(|k| k.as_str()).unwrap_or("unknown").to_string();
                        Some((file, name, line, kind))
                    })
                    .collect()
            })
            .unwrap_or_default();

        let max_depth = args["max_depth"].as_u64().unwrap_or(2).clamp(0, 6) as usize;
        let max_nodes = args["max_nodes"].as_u64().unwrap_or(200).clamp(1, 2000) as usize;

        if files.is_empty() && symbols.is_empty() {
            return Err(anyhow::anyhow!("Provide files and/or symbols"));
        }

        let store: Arc<dyn GraphStore> = match config.storage.backend {
            crate::config::StorageBackend::Sqlite => {
                let db_path = crate::paths::sqlite_storage_db_path(config)?;
                Arc::new(crate::graphstore::sqlite::SqliteGraphStore::new(db_path)?)
            }
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                Arc::new(crate::graphstore::postgres::PostgresGraphStore::new(client, schema))
            }
        };
        store.init().await?;

        let mut seeds: Vec<NodeRef> = Vec::new();
        for f in files {
            seeds.push(NodeRef::File { path: f });
        }
        for (file, name, line, kind) in symbols {
            seeds.push(NodeRef::Symbol { file, name, line, kind });
        }

        let out = store
            .impact_expand(seeds, max_depth, max_nodes, 250)
            .await?;

        let mut text = String::new();
        text.push_str(&format!(
            "Impact analysis: nodes={} max_depth={} max_nodes={}\n\n",
            out.len(),
            max_depth,
            max_nodes
        ));
        for n in out.iter() {
            text.push_str(&format!("- depth {}: {:?}\n", n.depth, n.node));
            if !n.reason_path.is_empty() {
                let mut chain = String::new();
                for (k, step) in &n.reason_path {
                    chain.push_str(&format!(" --{}--> {:?}", k.as_str(), step));
                }
                text.push_str(&format!("  reason:{}\n", chain));
            }
        }

        text.push_str("\nSuggested validation:\n");
        let mut tests: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for n in out.iter() {
            if let NodeRef::Symbol { name, kind, .. } = &n.node {
                if kind == "test" {
                    tests.insert(name.clone());
                }
            }
        }

        if tests.is_empty() {
            text.push_str("- `cargo test`\n");
        } else {
            text.push_str("- Targeted tests (from graph_index):\n");
            for t in tests.iter().take(12) {
                text.push_str(&format!("  - `cargo test {}`\n", t));
            }
            if tests.len() > 12 {
                text.push_str(&format!("  - ({} more…)\n", tests.len() - 12));
            }
            text.push_str("- Full suite fallback:\n");
            text.push_str("  - `cargo test`\n");
        }
        Ok(text)
    }
}

#[cfg(test)]
mod impact_analyze_tests {
    use super::*;
    use crate::graphstore::{Edge, EdgeKind, FileNode, GraphStore, NodeRef, SymbolNode};

    #[tokio::test]
    async fn impact_analyze_suggests_targeted_tests_when_present() {
        let tmp_db = std::env::temp_dir().join(format!("omen_impact_{}.db", uuid::Uuid::new_v4()));
        let store = crate::graphstore::sqlite::SqliteGraphStore::new(&tmp_db).unwrap();
        store.init().await.unwrap();

        store
            .upsert_file(FileNode {
                path: "src/lib.rs".to_string(),
                lang: "rust".to_string(),
                cache_key: "k".to_string(),
                modified_ms: 1,
            })
            .await
            .unwrap();
        store
            .replace_symbols(
                "src/lib.rs",
                vec![
                    SymbolNode {
                        file_path: "src/lib.rs".to_string(),
                        name: "do_thing".to_string(),
                        kind: "fn".to_string(),
                        line: 1,
                        end_line: 1,
                        signature: None,
                    },
                    SymbolNode {
                        file_path: "src/lib.rs".to_string(),
                        name: "unit_smoke".to_string(),
                        kind: "test".to_string(),
                        line: 20,
                        end_line: 20,
                        signature: None,
                    },
                ],
            )
            .await
            .unwrap();
        store
            .replace_edges(
                "src/lib.rs",
                vec![
                    Edge {
                        src: NodeRef::File {
                            path: "src/lib.rs".to_string(),
                        },
                        kind: EdgeKind::Contains,
                        dst: NodeRef::Symbol {
                            file: "src/lib.rs".to_string(),
                            name: "do_thing".to_string(),
                            line: 1,
                            kind: "fn".to_string(),
                        },
                    },
                    Edge {
                        src: NodeRef::File {
                            path: "src/lib.rs".to_string(),
                        },
                        kind: EdgeKind::Contains,
                        dst: NodeRef::Symbol {
                            file: "src/lib.rs".to_string(),
                            name: "unit_smoke".to_string(),
                            line: 20,
                            kind: "test".to_string(),
                        },
                    },
                ],
            )
            .await
            .unwrap();

        let mut cfg = Config::default();
        cfg.storage.backend = crate::config::StorageBackend::Sqlite;
        cfg.storage.sqlite.path = Some(tmp_db.to_string_lossy().to_string());
        let tool = ImpactAnalyzeTool;
        let out = tool
            .execute(
                serde_json::json!({
                    "files": ["src/lib.rs"],
                    "max_depth": 1,
                    "max_nodes": 50
                }),
                &cfg.security,
                &cfg,
            )
            .await
            .unwrap();
        assert!(out.contains("cargo test unit_smoke"));
    }
}
