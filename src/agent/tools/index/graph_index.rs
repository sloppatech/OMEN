pub struct GraphIndexTool;

#[async_trait]
impl Tool for GraphIndexTool {
    fn name(&self) -> &str { "graph_index" }

    fn description(&self) -> &str {
        "Build a deterministic code graph (files + symbols + best-effort edges) into GraphStore. SQLite backend stores into the same DB as sessions (omen.db). Postgres backend stores into the configured schema."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Root directory to index. Defaults to '.'." },
                "force": { "type": "boolean", "description": "If true, reindex all files. Defaults to false." },
                "extensions": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Extensions to include. Defaults to [\"rs\",\"go\",\"c\",\"h\"]."
                }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        use crate::graphstore::{Edge, EdgeKind, FileNode, GraphStore, NodeRef, SymbolNode};
        use sha2::{Digest, Sha256};
        use tree_sitter::{Parser, Query, QueryCursor};

        let path_str = args["path"].as_str().unwrap_or(".");
        let force = args["force"].as_bool().unwrap_or(false);
        let extensions: Vec<String> = args["extensions"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_ascii_lowercase())).collect())
            .unwrap_or_else(|| vec!["rs".to_string(), "go".to_string(), "c".to_string(), "h".to_string()]);

        let root = validate_path(path_str, security)?;
        let walker = ignore::WalkBuilder::new(&root).standard_filters(true).build();
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        for entry in walker.flatten() {
            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            let p = entry.path();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            if extensions.contains(&ext) {
                files.push(p.to_path_buf());
            }
        }
        files.sort();
        if files.is_empty() {
            return Ok(format!("No files found under {} matching {:?}", root.display(), extensions));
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

        // Persist extraction version stamps for traceability.
        let _ = store
            .set_meta("graph_index.rust_tag_query_sha256", &crate::indexer::rust_tag_query_sha256())
            .await;

        const RUST_CALL_QUERY: &str = r#"
            (call_expression
                function: (identifier) @callee
            ) @call
        "#;
        let mut call_h = Sha256::new();
        call_h.update(RUST_CALL_QUERY.as_bytes());
        let _ = store
            .set_meta("graph_index.rust_call_query_sha256", &format!("{:x}", call_h.finalize()))
            .await;

        let mut indexed = 0usize;
        let mut skipped = 0usize;
        let mut total_symbols = 0usize;
        let mut total_edges = 0usize;

        for p in files.iter() {
            let content = match fs::read_to_string(p) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let rel = p.strip_prefix(&root).unwrap_or(p).to_string_lossy().to_string();
            let cache_key = crate::indexer::codebase::compute_cache_key(&content);
            if !force {
                if let Ok(Some(prev)) = store.get_file_cache_key(&rel).await {
                    if prev == cache_key {
                        skipped += 1;
                        continue;
                    }
                }
            }

            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let lang = match ext.as_str() {
                "rs" => "rust",
                "go" => "go",
                "c" | "h" => "c",
                _ => "unknown",
            }
            .to_string();

            let modified_ms = std::fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);

            store
                .upsert_file(FileNode {
                    path: rel.clone(),
                    lang,
                    cache_key: cache_key.clone(),
                    modified_ms,
                })
                .await?;

            let mut tags: Vec<crate::indexer::Tag> =
                crate::indexer::extract_tags(p, &content).unwrap_or_default();

            if ext == "rs" {
                let mut tests = rust_test_tags(&content);
                tests.retain(|t| !tags.iter().any(|x| x.name == t.name && x.line == t.line));
                tags.extend(tests);
            }

            let mut symbols: Vec<SymbolNode> = Vec::new();
            for t in tags.iter() {
                symbols.push(SymbolNode {
                    file_path: rel.clone(),
                    name: t.name.clone(),
                    kind: t.kind.clone(),
                    line: t.line as i64,
                    end_line: t.end_line as i64,
                    signature: t.signature.clone(),
                });
            }
            total_symbols += symbols.len();
            store.replace_symbols(&rel, symbols.clone()).await?;

            let mut edges: Vec<Edge> = Vec::new();
            for s in symbols.iter() {
                edges.push(Edge {
                    src: NodeRef::File { path: rel.clone() },
                    kind: EdgeKind::Contains,
                    dst: NodeRef::Symbol {
                        file: rel.clone(),
                        name: s.name.clone(),
                        line: s.line,
                        kind: s.kind.clone(),
                    },
                });
            }

            // Best-effort Rust edges: ref within file + mod file edges.
            if ext == "rs" && !tags.is_empty() {
                let name_to_primary: std::collections::BTreeMap<String, (i64, String)> = tags
                    .iter()
                    .map(|t| (t.name.clone(), (t.line as i64, t.kind.clone())))
                    .collect();
                let lines: Vec<&str> = content.lines().collect();
                for t in tags.iter() {
                    if t.kind != "fn" {
                        // Keep this best-effort reference extraction focused on functions to avoid
                        // flooding edges from large items (impl blocks, structs, etc.).
                        continue;
                    }
                    let start = (t.line.saturating_sub(1)).min(lines.len());
                    let end = t.end_line.min(lines.len());
                    let snippet = lines.get(start..end).unwrap_or(&[]).join("\n");
                    let idents = rust_identifiers_in_snippet(&snippet);
                    for ident in idents {
                        if ident == t.name {
                            continue;
                        }
                        if let Some((dst_line, dst_kind)) = name_to_primary.get(&ident) {
                            edges.push(Edge {
                                src: NodeRef::Symbol {
                                    file: rel.clone(),
                                    name: t.name.clone(),
                                    line: t.line as i64,
                                    kind: t.kind.clone(),
                                },
                                kind: EdgeKind::Ref,
                                dst: NodeRef::Symbol {
                                    file: rel.clone(),
                                    name: ident.clone(),
                                    line: *dst_line,
                                    kind: dst_kind.clone(),
                                },
                            });
                        }
                    }
                }

                // Best-effort intra-file Call edges via tree-sitter query (identifier calls only).
                let mut parser = Parser::new();
                if parser.set_language(&tree_sitter_rust::language()).is_ok() {
                    if let Some(tree) = parser.parse(&content, None) {
                        if let Ok(query) = Query::new(&tree_sitter_rust::language(), RUST_CALL_QUERY) {
                            let mut cursor = QueryCursor::new();
                            for m in cursor.matches(&query, tree.root_node(), content.as_bytes()) {
                                for cap in m.captures {
                                    let cap_name = query.capture_names()[cap.index as usize];
                                    if cap_name != "callee" {
                                        continue;
                                    }
                                    let callee = cap.node.utf8_text(content.as_bytes()).unwrap_or("").to_string();
                                    let Some((dst_line, dst_kind)) = name_to_primary.get(&callee) else { continue };

                                    // Find nearest enclosing function_item for the callsite.
                                    let mut cur = cap.node;
                                    let mut caller: Option<(String, i64)> = None;
                                    while let Some(p) = cur.parent() {
                                        if p.kind() == "function_item" {
                                            if let Some(id) = p.child_by_field_name("name") {
                                                let nm = id.utf8_text(content.as_bytes()).unwrap_or("").to_string();
                                                let line = (p.start_position().row + 1) as i64;
                                                if !nm.is_empty() {
                                                    caller = Some((nm, line));
                                                }
                                            }
                                            break;
                                        }
                                        cur = p;
                                    }
                                    let Some((src_name, src_line)) = caller else { continue };

                                    edges.push(Edge {
                                        src: NodeRef::Symbol {
                                            file: rel.clone(),
                                            name: src_name,
                                            line: src_line,
                                            kind: "fn".to_string(),
                                        },
                                        kind: EdgeKind::Call,
                                        dst: NodeRef::Symbol {
                                            file: rel.clone(),
                                            name: callee,
                                            line: *dst_line,
                                            kind: dst_kind.clone(),
                                        },
                                    });
                                }
                            }
                        }
                    }
                }

                for target in rust_mod_targets(&content) {
                    if let Some(rel_target) = resolve_rust_mod(&root, p, &target) {
                        edges.push(Edge {
                            src: NodeRef::File { path: rel.clone() },
                            kind: EdgeKind::Mod,
                            dst: NodeRef::File { path: rel_target },
                        });
                    }
                }
            }

            // Sort edges deterministically.
            edges.sort_by(|a, b| format!("{:?}", a).cmp(&format!("{:?}", b)));
            total_edges += edges.len();
            store.replace_edges(&rel, edges).await?;

            indexed += 1;
            tokio::task::yield_now().await;
        }

        // Version stamps / metadata for traceability.
        let _ = store
            .set_meta("graph_index.omen_version", env!("CARGO_PKG_VERSION"))
            .await;
        let _ = store
            .set_meta("graph_indexed_at", &chrono::Utc::now().to_rfc3339())
            .await;
        let _ = store
            .set_meta("graph_index.extensions", &extensions.join(","))
            .await;

        Ok(format!(
            "graph_index: {} files scanned, {} indexed, {} skipped (unchanged). symbols={} edges={}",
            files.len(),
            indexed,
            skipped,
            total_symbols,
            total_edges
        ))
    }
}

fn rust_test_tags(content: &str) -> Vec<crate::indexer::Tag> {
    // Deterministic best-effort extraction:
    // - Look for `#[test]` / `#[tokio::test]` (optionally with args)
    // - Associate it with the next `fn name` line (optionally `async fn`)
    //
    // We keep this intentionally simple and line-based to avoid depending on more
    // complex attribute grammar patterns.
    let re_attr = regex::Regex::new(r"^\s*#\s*\[\s*(?:tokio::\s*)?test\b").ok();
    let re_fn = regex::Regex::new(r"^\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\b").ok();
    if re_attr.is_none() || re_fn.is_none() {
        return Vec::new();
    }
    let re_attr = re_attr.unwrap();
    let re_fn = re_fn.unwrap();

    let lines: Vec<&str> = content.lines().collect();
    let mut out: Vec<crate::indexer::Tag> = Vec::new();

    let mut i = 0usize;
    while i < lines.len() {
        if !re_attr.is_match(lines[i]) {
            i += 1;
            continue;
        }
        // Scan forward for the next function signature (allow a few attribute lines).
        let mut j = i + 1;
        while j < lines.len() && j <= i + 8 {
            let line = lines[j];
            if let Some(cap) = re_fn.captures(line) {
                let name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                if !name.is_empty() {
                    let line_no = j + 1;
                    out.push(crate::indexer::Tag {
                        name,
                        kind: "test".to_string(),
                        line: line_no,
                        end_line: line_no,
                        signature: None,
                    });
                }
                break;
            }
            // If we see a non-attribute non-empty line, abort early (attribute isn't for a fn).
            if !line.trim().is_empty() && !line.trim_start().starts_with('#') {
                break;
            }
            j += 1;
        }
        i = j.max(i + 1);
    }

    out
}

fn rust_mod_targets(content: &str) -> Vec<String> {
    use tree_sitter::{Parser, Query, QueryCursor};
    let mut parser = Parser::new();
    if parser.set_language(&tree_sitter_rust::language()).is_err() {
        return Vec::new();
    }
    let Some(tree) = parser.parse(content, None) else {
        return Vec::new();
    };

    let query_str = r#"
      (mod_item name: (identifier) @name)
    "#;
    let query = match Query::new(&tree_sitter_rust::language(), query_str) {
        Ok(q) => q,
        Err(_) => return Vec::new(),
    };
    let mut cursor = QueryCursor::new();
    let mut out = std::collections::BTreeSet::new();
    for m in cursor.matches(&query, tree.root_node(), content.as_bytes()) {
        for cap in m.captures {
            if let Ok(text) = cap.node.utf8_text(content.as_bytes()) {
                let t = text.trim();
                if !t.is_empty() {
                    out.insert(t.to_string());
                }
            }
        }
    }
    out.into_iter().collect()
}

fn resolve_rust_mod(root: &std::path::Path, current_file: &std::path::Path, mod_name: &str) -> Option<String> {
    let dir = current_file.parent()?;
    let cand1 = dir.join(format!("{}.rs", mod_name));
    let cand2 = dir.join(mod_name).join("mod.rs");
    let target = if cand1.exists() { cand1 } else if cand2.exists() { cand2 } else { return None };
    Some(
        target
            .strip_prefix(root)
            .unwrap_or(&target)
            .to_string_lossy()
            .to_string(),
    )
}

#[cfg(test)]
mod graph_index_tests {
    use super::*;

    #[test]
    fn rust_test_tags_detects_test_and_tokio_test() {
        let src = r#"
            #[test]
            fn unit_a() {}

            #[tokio::test]
            async fn unit_b() {}

            #[should_panic]
            #[test]
            fn unit_c() {}
        "#;
        let tags = rust_test_tags(src);
        let names: std::collections::BTreeSet<String> = tags.into_iter().map(|t| t.name).collect();
        assert!(names.contains("unit_a"));
        assert!(names.contains("unit_b"));
        assert!(names.contains("unit_c"));
    }
}
