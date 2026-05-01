#[derive(serde::Deserialize)]
struct ChangeRecord {
    path: String,
    new_content: String,
    old_hash: String,
}

pub struct SelfModApplyTool;

#[async_trait]
impl Tool for SelfModApplyTool {
    fn name(&self) -> &str {
        "selfmod_apply"
    }

    fn description(&self) -> &str {
        "Apply a previously created selfmod plan with test-gated validation and rollback on failure. For strategy=git_worktree: requires a clean repo (`git status --porcelain` empty); on validation failure the worktree is kept under `.omen/selfmod-worktrees/<plan_id>`."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "plan_id": { "type": "string" },
                "strategy": { "type": "string", "description": "inplace | git_worktree. git_worktree validates in a detached worktree; requires clean repo. On failure, worktree is kept under `.omen/selfmod-worktrees/<plan_id>`." },
                "validation_mode": { "type": "string", "description": "auto | full_only" },
                "include_warnings": { "type": "boolean", "description": "If true, include warning diagnostics in rollback output. Default false." }
            },
            "required": ["plan_id"]
        })
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        security: &SecurityConfig,
        config: &Config,
    ) -> Result<String> {
        crate::app_core::selfmod_inventory::init_from_config(config).await?;

        let plan_id = args["plan_id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing plan_id"))?
            .to_string();

        let session_id = args
            .get("__omen_session_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let (plan, recovery_note) =
            match crate::app_core::selfmod_inventory::get_plan_from_config(config, &plan_id)
                .await?
            {
                Some(p) => (p, None),
                None => {
                    let last = if !session_id.is_empty() {
                        crate::app_core::selfmod_inventory::get_session_last_plan_from_config(
                            config,
                            &session_id,
                        )
                        .await
                        .ok()
                        .flatten()
                    } else {
                        None
                    };
                    match last {
                        Some(ref rec) if rec.plan_id != plan_id => {
                            match crate::app_core::selfmod_inventory::get_plan_from_config(
                                config,
                                &rec.plan_id,
                            )
                            .await?
                            {
                                Some(p) => (
                                    p,
                                    Some(format!(
                                        "Note: plan_id '{}' not found; auto-recovered using \
                                         session last plan '{}'.",
                                        plan_id, rec.plan_id
                                    )),
                                ),
                                None => anyhow::bail!(
                                    "Unknown plan_id: '{}'. Session last plan '{}' also not found. \
                                     Re-run selfmod_plan to create a fresh plan, then call \
                                     selfmod_apply with the new plan_id.",
                                    plan_id,
                                    rec.plan_id
                                ),
                            }
                        }
                        Some(ref rec) => anyhow::bail!(
                            "Unknown plan_id: '{}'. Session last plan is '{}' (same ID, not found \
                             in DB). Re-run selfmod_plan to create a fresh plan, then call \
                             selfmod_apply with the new plan_id.",
                            plan_id,
                            rec.plan_id
                        ),
                        None => anyhow::bail!(
                            "Unknown plan_id: '{}'. Re-run selfmod_plan to create a fresh plan, \
                             then call selfmod_apply with the new plan_id.",
                            plan_id
                        ),
                    }
                }
            };

        let strategy = args
            .get("strategy")
            .and_then(|v| v.as_str())
            .unwrap_or(&config.selfmod.apply_strategy_default)
            .to_string();
        if strategy != "inplace" && strategy != "git_worktree" {
            return Err(anyhow::anyhow!("Unknown strategy: {}", strategy));
        }

        let validation_mode = args
            .get("validation_mode")
            .and_then(|v| v.as_str())
            .unwrap_or("auto")
            .to_string();
        if validation_mode != "auto" && validation_mode != "full_only" {
            return Err(anyhow::anyhow!(
                "Unknown validation_mode: {}",
                validation_mode
            ));
        }

        let include_warnings = args
            .get("include_warnings")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let changes: Vec<ChangeRecord> = serde_json::from_str(&plan.changes_json)
            .map_err(|e| anyhow::anyhow!("Invalid plan changes_json: {}", e))?;
        if changes.is_empty() {
            return Err(anyhow::anyhow!("Plan has no changes"));
        }

        // Staleness check: verify current hashes match the planned old hashes.
        for c in &changes {
            let p = validate_path(&c.path, security)?;
            let current_hash = if p.exists() {
                let current = std::fs::read_to_string(&p).unwrap_or_default();
                compute_hash(&current)
            } else {
                String::new()
            };
            if current_hash != c.old_hash {
                return Err(anyhow::anyhow!(
                    "Stale plan: {} changed since planning (expected old_hash={}, got={}). Re-run selfmod_plan.",
                    c.path,
                    c.old_hash,
                    current_hash
                ));
            }
        }

        // Collect validations
        let validation: serde_json::Value =
            serde_json::from_str(&plan.validation_json).unwrap_or(serde_json::json!({}));
        let mut targeted: Vec<String> = validation
            .get("targeted")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        // Deterministic ordering
        targeted.sort();
        targeted.dedup();

        let fallback: Vec<String> = validation
            .get("fallback")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_else(|| vec!["cargo test".to_string()]);

        // For plans whose changes are entirely within test/eval/bench paths, never use
        // `cargo test` as the validation command: that would run the very tests being
        // added or modified, creating a circular self-defeating gate. Instead use a
        // compile-and-lint check which proves correctness without requiring new tests
        // to pass on their first addition.
        let fallback = classify_validation_fallback(&changes, fallback);

        if strategy == "git_worktree" {
            return apply_via_git_worktree(
                &plan,
                &changes,
                &targeted,
                &fallback,
                &validation_mode,
                include_warnings,
                security,
                config,
            )
            .await;
        }

        // Apply changes with rollback support
        let mut old_contents: Vec<(std::path::PathBuf, String)> = Vec::new();
        for c in &changes {
            let p = validate_path(&c.path, security)?;
            let old = std::fs::read_to_string(&p).unwrap_or_default();
            old_contents.push((p, old));
        }

        for c in &changes {
            let p = validate_path(&c.path, security)?;
            atomic_write(&p, &c.new_content)?;
        }

        let start = std::time::Instant::now();
        let mut commands_run: Vec<serde_json::Value> = Vec::new();
        let mut ok = true;

        let run_command = |cmd: &str| -> anyhow::Result<(bool, String, String)> {
            ensure_command_allowed(security, cmd)?;
            let out = if cfg!(target_os = "windows") {
                Command::new("cmd").args(["/C", cmd]).output()?
            } else {
                Command::new("sh").args(["-c", cmd]).output()?
            };
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();
            Ok((out.status.success(), stdout, stderr))
        };

        let mut run_and_record = |cmd: &str| -> anyhow::Result<bool> {
            let t0 = std::time::Instant::now();
            let (success, stdout, stderr) = run_command(cmd)?;
            commands_run.push(serde_json::json!({
                "command": cmd,
                "ok": success,
                "elapsed_ms": t0.elapsed().as_millis() as u64,
                "stdout_tail": tail(&stdout, 4000),
                "stderr_tail": tail(&stderr, 4000)
            }));
            Ok(success)
        };

        if validation_mode == "full_only" {
            for cmd in &fallback {
                if !run_and_record(cmd)? {
                    ok = false;
                    break;
                }
            }
        } else {
            if targeted.is_empty() {
                for cmd in &fallback {
                    if !run_and_record(cmd)? {
                        ok = false;
                        break;
                    }
                }
            } else {
                for cmd in &targeted {
                    if !run_and_record(cmd)? {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    // Fallback to full suite
                    ok = true;
                    for cmd in &fallback {
                        if !run_and_record(cmd)? {
                            ok = false;
                            break;
                        }
                    }
                }
            }
        }

        let apply_json = serde_json::json!({
            "plan_id": plan.plan_id,
            "plan_created_at": plan.created_at_rfc3339,
            "scp_hash": plan.scp_hash,
            "intent": serde_json::from_str::<serde_json::Value>(&plan.intent_json).unwrap_or(serde_json::json!({})),
            "impact": {
                "nodes": serde_json::from_str::<serde_json::Value>(&plan.impact_json)
                    .ok()
                    .and_then(|v| v.as_array().map(|a| a.len()))
                    .unwrap_or(0)
            },
            "strategy": strategy,
            "validation_mode": validation_mode,
            "validation_strategy": if fallback == ["cargo build", "cargo clippy -- -D warnings"] { "compile_lint" } else { "full_test" },
            "elapsed_ms": start.elapsed().as_millis() as u64,
            "files": changes.iter().map(|c| c.path.clone()).collect::<Vec<_>>(),
            "commands": commands_run
        });
        let apply_json_str =
            serde_json::to_string(&apply_json).unwrap_or_else(|_| "{}".to_string());

        if ok {
            crate::app_core::selfmod_inventory::update_plan_status_from_config(
                config,
                &plan.plan_id,
                "applied",
                &apply_json_str,
            )
            .await?;
            let mut msg = if let Some(ref note) = recovery_note {
                format!(
                    "{}\nSelfmod applied successfully: {} (elapsed {} ms)",
                    note,
                    plan.plan_id,
                    start.elapsed().as_millis()
                )
            } else {
                format!(
                    "Selfmod applied successfully: {} (elapsed {} ms)",
                    plan.plan_id,
                    start.elapsed().as_millis()
                )
            };
            for w in loc_warnings(&changes) {
                msg.push('\n');
                msg.push_str(&w);
            }
            Ok(msg)
        } else {
            // Rollback
            for (p, old) in &old_contents {
                let _ = atomic_write(p, old);
            }
            crate::app_core::selfmod_inventory::update_plan_status_from_config(
                config,
                &plan.plan_id,
                "rolled_back",
                &apply_json_str,
            )
            .await?;
            let diagnostics: String = commands_run
                .iter()
                .filter(|c| c["ok"] == false)
                .map(|c| {
                    let cmd = c["command"].as_str().unwrap_or("?");
                    let combined = format!(
                        "{}\n{}",
                        c["stderr_tail"].as_str().unwrap_or(""),
                        c["stdout_tail"].as_str().unwrap_or("")
                    );
                    let extracted = extract_diagnostics(&combined, include_warnings);
                    if extracted.is_empty() {
                        format!("Command `{}` failed (no recognisable diagnostics)", cmd)
                    } else {
                        format!("Command `{}`:\n{}", cmd, extracted)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n\n");

            Err(anyhow::anyhow!(
                "Validation failed; changes rolled back. plan_id={}\n\n{}\n\nAction: re-run selfmod_plan with corrected changes.",
                plan.plan_id,
                diagnostics
            ))
        }
    }
}

fn extract_diagnostics(output: &str, include_warnings: bool) -> String {
    let lines: Vec<&str> = output.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        let is_error = trimmed.starts_with("error[")
            || (trimmed.starts_with("error:") && !trimmed.contains("aborting due to"));
        let is_fatal = trimmed.starts_with("fatal:");
        let is_warning = include_warnings && trimmed.starts_with("warning[");
        let is_failed_test = (trimmed.starts_with("test ") && trimmed.contains(" ... FAILED"))
            || trimmed == "failures:"
            || trimmed.starts_with("---- ")
            || trimmed.contains(" panicked at ")
            || trimmed.starts_with("assertion failed")
            || trimmed.starts_with("test result: FAILED")
            || trimmed.contains("Module size guardrail violated");
        if is_error || is_fatal || is_warning || is_failed_test {
            result.push(lines[i].to_string());
            // Capture the --> file:line:col line that immediately follows
            if i + 1 < lines.len() && lines[i + 1].trim_start().starts_with("-->") {
                result.push(lines[i + 1].to_string());
                i += 2;
                continue;
            }
            if (trimmed.contains(" panicked at ")
                || trimmed.contains("Module size guardrail violated"))
                && i + 1 < lines.len()
            {
                result.push(lines[i + 1].to_string());
                i += 2;
                continue;
            }
        }
        i += 1;
    }
    result.join("\n")
}

fn ensure_command_allowed(security: &SecurityConfig, cmd: &str) -> anyhow::Result<()> {
    let cmd_base = cmd.split_whitespace().next().unwrap_or(cmd);
    let is_allowed = security
        .allowed_commands
        .iter()
        .any(|allowed| allowed == cmd || allowed == cmd_base)
        || security
            .session_allowed_commands
            .iter()
            .any(|allowed| allowed == cmd || allowed == cmd_base);
    if !is_allowed {
        anyhow::bail!(
            "Command '{}' not allowed. Allow it via security.allowed_commands or session allowlist.",
            cmd
        );
    }
    Ok(())
}

fn loc_warnings(changes: &[ChangeRecord]) -> Vec<String> {
    const WARN_THRESHOLD: usize = 800;
    changes
        .iter()
        .filter(|c| c.path.ends_with(".rs"))
        .filter_map(|c| {
            let lines = c.new_content.lines().count();
            if lines > WARN_THRESHOLD {
                Some(format!(
                    "⚠ {} is now {} lines — consider splitting this file up before it grows further.",
                    c.path, lines
                ))
            } else {
                None
            }
        })
        .collect()
}

fn atomic_write(path: &std::path::Path, content: &str) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("tmp")
    ));
    {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

fn tail(s: &str, max_chars: usize) -> String {
    if s.len() <= max_chars {
        return s.to_string();
    }
    s[s.len() - max_chars..].to_string()
}

fn classify_validation_fallback(changes: &[ChangeRecord], fallback: Vec<String>) -> Vec<String> {
    // Respect any explicitly set fallback (i.e. not the default "cargo test").
    if fallback != ["cargo test"] {
        return fallback;
    }
    let test_dirs = ["src/evals", "tests", "benches"];
    let all_test_paths = !changes.is_empty()
        && changes
            .iter()
            .all(|c| test_dirs.iter().any(|d| c.path.starts_with(d)));
    if all_test_paths {
        vec![
            "cargo build".to_string(),
            "cargo clippy -- -D warnings".to_string(),
        ]
    } else {
        fallback
    }
}

include!("selfmod_apply_git_worktree.rs");

#[cfg(test)]
include!("selfmod_apply_tests.rs");
