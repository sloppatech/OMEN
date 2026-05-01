pub struct ContextExplainTool;
#[async_trait]
impl Tool for ContextExplainTool {
    fn name(&self) -> &str { "context_explain" }
    fn description(&self) -> &str {
        "Explain the last injected Structured Context Package (SCP) and the latest prompt-assembly manifest for this session, if present. Useful for auditing why certain context was included."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "max_lines": { "type": "integer", "description": "Maximum explain lines to return (default 120)." },
                "session_id": { "type": "string", "description": "Optional session id. When omitted, the core will inject the current session id automatically." }
            }
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        let max_lines = args["max_lines"].as_u64().unwrap_or(120).clamp(10, 400) as usize;

        let explicit_sid = args.get("session_id").and_then(|v| v.as_str());
        let injected_sid = args.get("__omen_session_id").and_then(|v| v.as_str());
        let session_id = explicit_sid.or(injected_sid);

        let mut out = String::new();
        if let Some(sid) = session_id {
            if let Some(snapshot) = crate::app_core::prompt_assembly::last_assembly_snapshot(sid) {
                out.push_str(&format!(
                    "Prompt assembly:\nProfile: {}\nIncluded: {}\nDropped: {}\nTokens: {}\n",
                    snapshot.profile,
                    snapshot.included_count,
                    snapshot.dropped_count,
                    snapshot.total_tokens
                ));

                if !snapshot.included.is_empty() {
                    out.push_str("Included artifacts:\n");
                    for artifact in snapshot.included.iter().take(20) {
                        out.push_str(&format!(
                            "- [{}] {} ({}, {} tokens)\n",
                            artifact.kind,
                            artifact.source,
                            artifact.compression_mode,
                            artifact.token_estimate
                        ));
                    }
                }

                if !snapshot.dropped.is_empty() {
                    out.push_str("Dropped artifacts:\n");
                    for dropped in snapshot.dropped.iter().take(20) {
                        out.push_str(&format!(
                            "- [{}] {} ({})\n",
                            dropped.artifact.kind,
                            dropped.artifact.source,
                            dropped.reason
                        ));
                    }
                }
                out.push('\n');
            }
        }

        let out_dir = std::path::PathBuf::from(config.context_pipeline.output_dir.clone());
        if !out_dir.exists() {
            if out.is_empty() {
                return Ok(format!(
                    "context_explain: SCP output directory does not exist: {}",
                    out_dir.display()
                ));
            }

            out.push_str(&format!(
                "context_explain: SCP output directory does not exist: {}",
                out_dir.display()
            ));
            let lines: Vec<&str> = out.lines().collect();
            return Ok(lines.into_iter().take(max_lines).collect::<Vec<_>>().join("\n"));
        }

        // Preferred (Phase 4): DB-backed session pointer, no filesystem scanning.
        if let Some(sid) = session_id {
            if let Ok(Some(last)) =
                crate::app_core::scp_inventory::get_session_last_scp_from_config(config, sid).await
            {
                out.push_str(&format!("Session: {}\nLast SCP: {}\n\n", sid, last.scp_hash));
                let plan_v: serde_json::Value = serde_json::from_str(&last.plan_json)?;

                if let Some(supps) = plan_v.get("supplements").and_then(|s| s.as_array()) {
                    if !supps.is_empty() {
                        out.push_str("Supplements:\n");
                        for s in supps.iter().take(50) {
                            let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown");
                            let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("untitled");
                            let provider = s.get("provider").and_then(|v| v.as_str()).unwrap_or("unknown");
                            let chars = s.get("chars").and_then(|v| v.as_u64()).unwrap_or(0);
                            out.push_str(&format!("- [{}] {} ({}, {} chars)\n", kind, title, provider, chars));
                        }
                        out.push('\n');
                    }
                }

                if let Some(items) = plan_v.get("items").and_then(|i| i.as_array()) {
                    out.push_str("Plan:\n");
                    for it in items.iter().take(200) {
                        let path = it.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                        let score = it.get("score").and_then(|s| s.as_i64()).unwrap_or(0);
                        out.push_str(&format!("- {} (score {})\n", path, score));
                        if let Some(reasons) = it.get("reasons").and_then(|r| r.as_array()) {
                            for r in reasons.iter().take(4) {
                                if let Some(rs) = r.as_str() {
                                    out.push_str(&format!("  - {}\n", rs));
                                }
                            }
                        }
                    }
                } else {
                    out.push_str("Plan: (plan JSON missing 'items')\n");
                }

                let lines: Vec<&str> = out.lines().collect();
                return Ok(lines.into_iter().take(max_lines).collect::<Vec<_>>().join("\n"));
            }
        }

        // Preferred: session-scoped pointer -> {hash}.plan.json
        if let Some(sid) = session_id {
            let safe_sid: String = sid
                .chars()
                .map(|c| match c {
                    'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
                    _ => '_',
                })
                .collect();
            let last_path = out_dir.join(format!(".omen_last_scp_{}.json", safe_sid));
            if last_path.exists() {
                let last_json = std::fs::read_to_string(&last_path)?;
                let last_v: serde_json::Value = serde_json::from_str(&last_json)?;
                let hash = last_v.get("scp_hash").and_then(|h| h.as_str()).unwrap_or("(unknown)");

                let plan_path = last_v
                    .get("plan_path")
                    .and_then(|p| p.as_str())
                    .map(|p| std::path::PathBuf::from(p))
                    .unwrap_or_else(|| out_dir.join(format!("{}.plan.json", hash)));

                out.push_str(&format!("Session: {}\nLast SCP: {}\n", sid, hash));
                out.push_str(&format!("Pointer: {}\n\n", last_path.display()));

                if plan_path.exists() {
                    let plan_json = std::fs::read_to_string(&plan_path)?;
                    let plan_v: serde_json::Value = serde_json::from_str(&plan_json)?;
                    out.push_str(&format!("Plan file: {}\n", plan_path.display()));

                    if let Some(supps) = plan_v.get("supplements").and_then(|s| s.as_array()) {
                        if !supps.is_empty() {
                            out.push_str("Supplements:\n");
                            for s in supps.iter().take(50) {
                                let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown");
                                let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("untitled");
                                let provider = s.get("provider").and_then(|v| v.as_str()).unwrap_or("unknown");
                                let chars = s.get("chars").and_then(|v| v.as_u64()).unwrap_or(0);
                                out.push_str(&format!("- [{}] {} ({}, {} chars)\n", kind, title, provider, chars));
                            }
                            out.push('\n');
                        }
                    }

                    if let Some(items) = plan_v.get("items").and_then(|i| i.as_array()) {
                        out.push_str("Plan:\n");
                        for it in items.iter().take(200) {
                            let path = it.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                            let score = it.get("score").and_then(|s| s.as_i64()).unwrap_or(0);
                            out.push_str(&format!("- {} (score {})\n", path, score));
                            if let Some(reasons) = it.get("reasons").and_then(|r| r.as_array()) {
                                for r in reasons.iter().take(4) {
                                    if let Some(rs) = r.as_str() {
                                        out.push_str(&format!("  - {}\n", rs));
                                    }
                                }
                            }
                        }
                    } else {
                        out.push_str("Plan: (plan JSON missing 'items')\n");
                    }
                } else {
                    out.push_str(&format!(
                        "Plan file not found: {}\n\nTip: enable context_pipeline.auto_build and ensure SCP output dir is persistent.\n",
                        plan_path.display()
                    ));
                }

                let lines: Vec<&str> = out.lines().collect();
                return Ok(lines.into_iter().take(max_lines).collect::<Vec<_>>().join("\n"));
            }
        }

        // Fallback: most recent `*.plan.json` under output dir.
        let mut entries: Vec<(std::time::SystemTime, std::path::PathBuf)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&out_dir) {
            for e in rd.flatten() {
                let p = e.path();
                let file_name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !file_name.ends_with(".plan.json") {
                    continue;
                }
                let mt = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                entries.push((mt, p));
            }
        }
        entries.sort_by_key(|(t, _)| *t);
        let Some((_, latest_plan)) = entries.last() else {
            if out.is_empty() {
                return Ok(format!(
                    "context_explain: No SCP plan files found under {} (expected '*.plan.json')",
                    out_dir.display()
                ));
            }

            out.push_str(&format!(
                "context_explain: No SCP plan files found under {} (expected '*.plan.json')",
                out_dir.display()
            ));
            let lines: Vec<&str> = out.lines().collect();
            return Ok(lines.into_iter().take(max_lines).collect::<Vec<_>>().join("\n"));
        };

        let json = std::fs::read_to_string(&latest_plan)?;
        let v: serde_json::Value = serde_json::from_str(&json)?;
        let hash = v.get("scp_hash").and_then(|h| h.as_str()).unwrap_or("(unknown)");

        out.push_str(&format!("Last SCP: {}\nPlan file: {}\n\n", hash, latest_plan.display()));
        if let Some(supps) = v.get("supplements").and_then(|s| s.as_array()) {
            if !supps.is_empty() {
                out.push_str("Supplements:\n");
                for s in supps.iter().take(50) {
                    let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown");
                    let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("untitled");
                    let provider = s.get("provider").and_then(|v| v.as_str()).unwrap_or("unknown");
                    let chars = s.get("chars").and_then(|v| v.as_u64()).unwrap_or(0);
                    out.push_str(&format!("- [{}] {} ({}, {} chars)\n", kind, title, provider, chars));
                }
                out.push('\n');
            }
        }
        if let Some(items) = v.get("items").and_then(|i| i.as_array()) {
            out.push_str("Plan:\n");
            for it in items.iter().take(200) {
                let path = it.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                let score = it.get("score").and_then(|s| s.as_i64()).unwrap_or(0);
                out.push_str(&format!("- {} (score {})\n", path, score));
                if let Some(reasons) = it.get("reasons").and_then(|r| r.as_array()) {
                    for r in reasons.iter().take(4) {
                        if let Some(rs) = r.as_str() {
                            out.push_str(&format!("  - {}\n", rs));
                        }
                    }
                }
            }
        } else {
            out.push_str("Plan: (plan JSON missing 'items')\n");
        }

        let lines: Vec<&str> = out.lines().collect();
        Ok(lines.into_iter().take(max_lines).collect::<Vec<_>>().join("\n"))
    }
}
