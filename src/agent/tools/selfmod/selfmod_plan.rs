pub struct SelfModPlanTool;

fn is_rust_source_path(path: &str) -> bool {
    path.ends_with(".rs")
}

include!("selfmod_epistemic_guard.rs");
include!("selfmod_rust_guard.rs");

#[async_trait]
impl Tool for SelfModPlanTool {
    fn name(&self) -> &str {
        "selfmod_plan"
    }

    fn description(&self) -> &str {
        "Create a self-modification plan (intent + proposed changes) with deterministic impact analysis and a validation plan. Does not modify the repo. ONE FILE PER CALL — submit one change per selfmod_plan call, then selfmod_apply it before planning the next file. BEFORE calling this: orient with index_status → codebase_index (if stale), then locate relevant symbols with codebase_search_symbol or codebase_search. Use search_replace_blocks for targeted edits (fuzzy-matched — minor wording differences tolerated); use new_content only for new files or complete rewrites of small files (<80 lines); use unified_diff for large file edits when you have exact line numbers."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "intent": {
                    "type": "object",
                    "properties": {
                        "what": { "type": "string" },
                        "why": { "type": "string" },
                        "risks": { "type": "string" }
                    },
                    "required": ["what","why","risks"]
                },
                "changes": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "path": { "type": "string" },
                            "search_replace_blocks": {
                                "type": "array",
                                "description": "RECOMMENDED for targeted edits. Provide before/after text blocks; the tool finds the location using fuzzy matching — minor wording or whitespace differences are tolerated. Each block must match exactly once.",
                                "items": {
                                    "type": "object",
                                    "properties": {
                                        "search": { "type": "string", "description": "Exact text to find in the file (must match exactly once). Copy verbatim from read_file output, including indentation." },
                                        "replace": { "type": "string", "description": "Replacement text." }
                                    },
                                    "required": ["search", "replace"]
                                }
                            },
                            "new_content": {
                                "type": "string",
                                "description": "Full proposed file contents. Only use for new files or complete rewrites. If unified_diff is also provided, unified_diff wins."
                            },
                            "unified_diff": {
                                "type": "string",
                                "description": "Unified diff. Accepted for human-authored plans. For agent use, prefer search_replace_blocks — it does not require line-number arithmetic. If both unified_diff and new_content are provided, unified_diff wins."
                            }
                        },
                        "required": ["path"],
                        "anyOf": [
                            { "required": ["search_replace_blocks"] },
                            { "required": ["new_content"] },
                            { "required": ["unified_diff"] }
                        ]
                    }
                },
                "impact": {
                    "type": "object",
                    "properties": {
                        "max_depth": { "type": "integer" },
                        "max_nodes": { "type": "integer" }
                    }
                },
                "include_diff": {
                    "type": "boolean",
                    "description": "If true (default), compute and persist a unified diff preview for each change."
                },
                "diff_context_lines": {
                    "type": "integer",
                    "description": "Unified diff context lines (default 3)."
                },
                "diff_max_chars": {
                    "type": "integer",
                    "description": "Max chars of diff preview included in tool output (default 20000). Stored diff in DB is not truncated."
                }
            },
            "required": ["intent","changes"]
        })
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        security: &SecurityConfig,
        config: &Config,
    ) -> Result<String> {
        use crate::graphstore::{GraphStore, NodeRef};

        crate::app_core::selfmod_inventory::init_from_config(config).await?;

        let intent = args
            .get("intent")
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("Missing intent"))?;
        // Accept `path` at the top level as a convenience for single-file plans.
        // Models sometimes pass path alongside changes rather than nested inside each item.
        let top_level_path = args.get("path").and_then(|v| v.as_str()).map(|s| s.to_string());
        let changes_arr = args
            .get("changes")
            .and_then(|v| v.as_array())
            .ok_or_else(|| anyhow::anyhow!("Missing changes"))?;
        // Inject top-level path into any change item that is missing its own path.
        let changes_arr_owned: Vec<serde_json::Value>;
        let changes_arr = if let Some(ref tlp) = top_level_path {
            changes_arr_owned = changes_arr
                .iter()
                .map(|item| {
                    if item.get("path").is_none() {
                        let mut patched = item.clone();
                        patched.as_object_mut().unwrap().insert(
                            "path".to_string(),
                            serde_json::Value::String(tlp.clone()),
                        );
                        patched
                    } else {
                        item.clone()
                    }
                })
                .collect();
            &changes_arr_owned
        } else {
            changes_arr
        };
        if changes_arr.is_empty() {
            return Err(anyhow::anyhow!("changes must be non-empty"));
        }
        let max_files = config.selfmod.max_files_per_plan;
        if max_files > 0 && changes_arr.len() > max_files {
            return Err(anyhow::anyhow!(
                "selfmod_plan received {} files but the limit is {} per call. \
                 Split into separate selfmod_plan → selfmod_apply calls, one file at a time. \
                 This keeps generation quality high and prevents token-budget exhaustion.",
                changes_arr.len(),
                max_files
            ));
        }

        let session_id = args
            .get("__omen_session_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let scp_hash = if session_id.is_empty() {
            String::new()
        } else {
            crate::app_core::scp_inventory::get_session_last_scp_from_config(config, &session_id)
                .await
                .ok()
                .flatten()
                .map(|r| r.scp_hash)
                .unwrap_or_default()
        };

        #[derive(serde::Serialize)]
        struct ChangeRecord {
            path: String,
            new_content: String,
            old_hash: String,
            diff: Option<String>,
        }

        let mut file_paths: Vec<String> = Vec::new();
        let mut records: Vec<ChangeRecord> = Vec::new();
        let mut notes_for_output: Vec<String> = Vec::new();
        let mut warnings_for_output: Vec<String> = Vec::new();
        let include_diff = args
            .get("include_diff")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let diff_context = args
            .get("diff_context_lines")
            .and_then(|v| v.as_u64())
            .unwrap_or(3)
            .clamp(0, 10) as usize;
        let diff_max_chars = args
            .get("diff_max_chars")
            .and_then(|v| v.as_u64())
            .unwrap_or(20_000)
            .clamp(1_000, 200_000) as usize;

        // P2: warn upfront if the default apply strategy is git_worktree but the repo is dirty,
        // so the model knows before creating the plan that selfmod_apply will fail.
        if config.selfmod.apply_strategy_default == "git_worktree" {
            if let Ok(out) = std::process::Command::new("git")
                .args(["status", "--porcelain"])
                .output()
            {
                let stdout = String::from_utf8_lossy(&out.stdout);
                if !stdout.trim().is_empty() {
                    warnings_for_output.push(
                        "git_worktree is the configured apply strategy but the repo has \
                         uncommitted changes — selfmod_apply will fail until the repo is clean. \
                         Commit first or pass strategy=inplace to selfmod_apply."
                            .to_string(),
                    );
                }
            }
        }

        let mut diff_previews_for_output: Vec<(String, String)> = Vec::new(); // (path, diff)
        for item in changes_arr {
            let path_str = item
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("Each change requires path"))?;

            let path = validate_path(path_str, security)?;
            let (old_content, old_hash) = if path.exists() {
                let current = std::fs::read_to_string(&path).unwrap_or_default();
                let h = compute_hash(&current);
                (current, h)
            } else {
                (String::new(), String::new())
            };

            let has_new_content = item.get("new_content").and_then(|v| v.as_str()).is_some();
            let unified_diff = item.get("unified_diff").and_then(|v| v.as_str());
            let srb = item.get("search_replace_blocks").and_then(|v| v.as_array());

            let (new_content, used_unified_diff) = if let Some(ud) = unified_diff {
                if has_new_content {
                    notes_for_output.push(format!(
                        "{}: both new_content and unified_diff provided; using unified_diff (ignoring new_content).",
                        path_str
                    ));
                }
                // IMPORTANT: If unified_diff is present, it is authoritative even if new_content exists.
                // If the diff fails to apply, error out (no fallback to new_content) to prevent snippet clobbering.
                (apply_unified_diff(path_str, &old_content, ud)?, true)
            } else if let Some(blocks) = srb {
                // search_replace_blocks: agent-preferred path, no line-number arithmetic required.
                let resolved = apply_search_replace_blocks(path_str, &old_content, blocks)?;
                notes_for_output.push(format!(
                    "{}: used search_replace_blocks ({} block(s)).",
                    path_str,
                    blocks.len()
                ));
                (resolved, false)
            } else if let Some(nc) = item.get("new_content").and_then(|v| v.as_str()) {
                (nc.to_string(), false)
            } else {
                return Err(anyhow::anyhow!(
                    "Each change requires search_replace_blocks, new_content, or unified_diff (path={})",
                    path_str
                ));
            };

            if old_content == new_content {
                return Err(anyhow::anyhow!(
                    "{}: plan would be a no-op (new_content matches current file).",
                    path_str
                ));
            }

            // P3: reject placeholder/stub content before it reaches disk.
            // A line that is solely an ellipsis comment signals the model fabricated a partial
            // reconstruction rather than supplying the full intended content.
            let has_stub_line = new_content.lines().any(|line| {
                let t = line.trim();
                t == "// ..."
                    || t == "// …"
                    || t == "/* ... */"
                    || t.starts_with("// ... (")
                    || t.starts_with("// …(")
                    || t.starts_with("// ... remaining")
                    || t.starts_with("// ...(")
            });
            if has_stub_line {
                return Err(anyhow::anyhow!(
                    "{}: plan rejected — new_content contains placeholder ellipsis lines \
                     (\"// ...\", \"// ... (rest of...\", etc.). \
                     Provide the complete intended content or use search_replace_blocks / \
                     unified_diff for targeted edits.",
                    path_str
                ));
            }

            if is_rust_source_path(path_str) {
                check_rust_brace_balance(&new_content).map_err(|e| {
                    anyhow::anyhow!(
                        "{}: rejecting plan due to unbalanced Rust braces: {}",
                        path_str,
                        e
                    )
                })?;
            }

            check_epistemic_integrity(path_str, &old_content, &new_content)?;

            if !used_unified_diff && !old_content.is_empty() {
                // Heuristic warning for the "snippet clobbers entire file" failure mode.
                // Only warn (do not error) so legitimate rewrite operations are still possible.
                let old_lines = old_content.lines().count();
                let new_lines = new_content.lines().count();
                if old_lines > 200 && new_lines < (old_lines / 2).max(1) {
                    warnings_for_output.push(format!(
                        "{}: warning: new_content is much smaller than the existing file ({} -> {} lines). Did you send a snippet? Prefer unified_diff.",
                        path_str, old_lines, new_lines
                    ));
                }
            }

            let diff = if include_diff {
                let d = if let Some(ud) = item.get("unified_diff").and_then(|v| v.as_str()) {
                    // Preserve the provided diff verbatim for auditability; it is what the model proposed.
                    ud.to_string()
                } else {
                    selfmod_unified_diff_text(path_str, &old_content, &new_content, diff_context)
                };
                // Keep output bounded; store full diff in DB.
                let mut for_out = d.clone();
                if for_out.len() > diff_max_chars {
                    for_out.truncate(diff_max_chars);
                    for_out.push_str("\n…(truncated)…\n");
                }
                diff_previews_for_output.push((path_str.to_string(), for_out));
                Some(d)
            } else {
                None
            };

            file_paths.push(path_str.to_string());
            records.push(ChangeRecord {
                path: path_str.to_string(),
                new_content,
                old_hash,
                diff,
            });
        }
        file_paths.sort();
        file_paths.dedup();

        // Impact analysis
        let max_depth = args
            .get("impact")
            .and_then(|v| v.get("max_depth"))
            .and_then(|v| v.as_u64())
            .unwrap_or(2)
            .clamp(0, 6) as usize;
        let max_nodes = args
            .get("impact")
            .and_then(|v| v.get("max_nodes"))
            .and_then(|v| v.as_u64())
            .unwrap_or(200)
            .clamp(1, 5000) as usize;

        let store: Arc<dyn GraphStore> = match config.storage.backend {
            crate::config::StorageBackend::Sqlite => {
                let db_path = crate::paths::sqlite_storage_db_path(config)?;
                Arc::new(crate::graphstore::sqlite::SqliteGraphStore::new(db_path)?)
            }
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                Arc::new(crate::graphstore::postgres::PostgresGraphStore::new(
                    client, schema,
                ))
            }
        };
        store.init().await?;
        let seeds: Vec<NodeRef> = file_paths
            .iter()
            .cloned()
            .map(|p| NodeRef::File { path: p })
            .collect();
        let impact_nodes = store
            .impact_expand(seeds, max_depth, max_nodes, 250)
            .await?;

        // Validation plan: targeted tests if any reachable test symbols exist; always include cargo test fallback.
        let mut test_names: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for n in &impact_nodes {
            if let NodeRef::Symbol { name, kind, .. } = &n.node {
                if kind == "test" {
                    test_names.insert(name.clone());
                }
            }
        }
        let targeted: Vec<String> = test_names
            .into_iter()
            .take(12)
            .map(|t| format!("cargo test {}", t))
            .collect();

        let validation_json = serde_json::json!({
            "mode": config.selfmod.default_validation,
            "targeted": targeted,
            "fallback": ["cargo test"]
        });

        let plan_id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let plan = crate::app_core::selfmod_inventory::SelfModPlan {
            plan_id: plan_id.clone(),
            session_id: session_id.clone(),
            created_at_rfc3339: now.clone(),
            scp_hash: scp_hash.clone(),
            intent_json: serde_json::to_string(&intent).unwrap_or_else(|_| "{}".to_string()),
            changes_json: serde_json::to_string(&records).unwrap_or_else(|_| "[]".to_string()),
            impact_json: serde_json::to_string(&impact_nodes).unwrap_or_else(|_| "[]".to_string()),
            validation_json: serde_json::to_string(&validation_json)
                .unwrap_or_else(|_| "{}".to_string()),
            status: "planned".to_string(),
            apply_json: "{}".to_string(),
        };
        crate::app_core::selfmod_inventory::insert_plan_from_config(config, &plan).await?;
        if !session_id.is_empty() {
            let rec = crate::app_core::selfmod_inventory::SessionLastSelfModPlan {
                session_id: session_id.clone(),
                plan_id: plan_id.clone(),
                updated_at_rfc3339: now,
            };
            let _ =
                crate::app_core::selfmod_inventory::set_session_last_plan_from_config(config, &rec)
                    .await;
        }

        let mut out = String::new();
        out.push_str(&format!("Selfmod plan created: {}\n", plan_id));
        out.push_str(&format!("plan_id: {}\n", plan_id));
        out.push_str(&format!(
            "selfmod_apply_args: {{\"plan_id\":\"{}\"}}\n",
            plan_id
        ));
        out.push_str("next_step: call selfmod_apply with exactly the plan_id above.\n");
        out.push_str(&format!("- files: {}\n", records.len()));
        out.push_str(&format!("- impact_nodes: {}\n", impact_nodes.len()));
        // Surface key next-step files deterministically, so the model is less likely to stop
        // after editing only the first file (e.g. adds methods but forgets callsites).
        {
            let mut impact_files: Vec<String> = impact_nodes
                .iter()
                .filter_map(|n| match &n.node {
                    NodeRef::File { path } => Some(path.clone()),
                    _ => None,
                })
                .collect();
            for p in &file_paths {
                impact_files.push(p.clone());
            }
            impact_files.sort();
            impact_files.dedup();
            let top_n = 8usize;
            let shown = impact_files.into_iter().take(top_n).collect::<Vec<_>>();
            if !shown.is_empty() {
                out.push_str(&format!(
                    "- impact_files_top{}: {}\n",
                    top_n,
                    shown.join(", ")
                ));
            }
        }
        if !scp_hash.is_empty() {
            out.push_str(&format!("- scp_hash: {}\n", scp_hash));
        }
        if !notes_for_output.is_empty() {
            out.push_str("- notes:\n");
            for n in &notes_for_output {
                out.push_str(&format!("  - {}\n", n));
            }
        }
        if !warnings_for_output.is_empty() {
            out.push_str("- warnings:\n");
            for w in &warnings_for_output {
                out.push_str(&format!("  - {}\n", w));
            }
        }
        out.push_str("- validations:\n");
        if targeted.is_empty() {
            out.push_str("  - cargo test\n");
        } else {
            for t in targeted {
                out.push_str(&format!("  - {}\n", t));
            }
            out.push_str("  - cargo test\n");
        }
        if include_diff && !diff_previews_for_output.is_empty() {
            out.push_str("\nDiff preview:\n");
            for (path, diff) in diff_previews_for_output {
                out.push_str(&format!("\n=== {} ===\n", path));
                out.push_str(&diff);
                if !diff.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        Ok(out)
    }
}

include!("selfmod_diff.rs");
include!("selfmod_search_replace.rs");

#[cfg(test)]
#[path = "selfmod_plan_tests.rs"]
mod selfmod_plan_tests;
