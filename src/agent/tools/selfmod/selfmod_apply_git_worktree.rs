async fn apply_via_git_worktree(
    plan: &crate::app_core::selfmod_inventory::SelfModPlan,
    changes: &[ChangeRecord],
    targeted: &[String],
    fallback: &[String],
    validation_mode: &str,
    include_warnings: bool,
    security: &SecurityConfig,
    config: &Config,
) -> Result<String> {
    let repo_root = std::env::current_dir()?;
    apply_via_git_worktree_at(
        &repo_root,
        plan,
        changes,
        targeted,
        fallback,
        validation_mode,
        include_warnings,
        security,
        config,
    )
    .await
}

async fn apply_via_git_worktree_at(
    repo_root: &std::path::Path,
    plan: &crate::app_core::selfmod_inventory::SelfModPlan,
    changes: &[ChangeRecord],
    targeted: &[String],
    fallback: &[String],
    validation_mode: &str,
    include_warnings: bool,
    security: &SecurityConfig,
    config: &Config,
) -> Result<String> {
    // Prechecks: git present + inside a worktree + clean repo.
    let (ok, out, err) = run_git(repo_root, &["rev-parse", "--is-inside-work-tree"])?;
    if !ok {
        return Err(anyhow::anyhow!(
            "git worktree strategy requires a git repo. git rev-parse failed.\n{}\n{}",
            err,
            out
        ));
    }

    let (ok, out, err) = run_git(repo_root, &["status", "--porcelain"])?;
    if !ok {
        return Err(anyhow::anyhow!(
            "git status failed (required for git_worktree strategy).\n{}\n{}",
            err,
            out
        ));
    }
    if !out.trim().is_empty() {
        return Err(anyhow::anyhow!(
            "git_worktree strategy requires a clean repo (no uncommitted changes). `git status --porcelain` was non-empty."
        ));
    }

    let repo_root_can = repo_root.canonicalize().unwrap_or_else(|_| repo_root.to_path_buf());
    let worktree_root = repo_root_can
        .join(".omen")
        .join("selfmod-worktrees")
        .join(&plan.plan_id);
    if worktree_root.exists() {
        return Err(anyhow::anyhow!(
            "Worktree path already exists: {}",
            worktree_root.display()
        ));
    }
    std::fs::create_dir_all(worktree_root.parent().unwrap_or(&repo_root_can))?;

    let (ok, out, err) = run_git(
        &repo_root_can,
        &[
            "worktree",
            "add",
            "--detach",
            worktree_root.to_string_lossy().as_ref(),
            "HEAD",
        ],
    )?;
    if !ok {
        return Err(anyhow::anyhow!(
            "git worktree add failed.\n{}\n{}",
            err,
            out
        ));
    }

    let worktree_root_can = worktree_root
        .canonicalize()
        .unwrap_or_else(|_| worktree_root.clone());

    // Apply changes to the worktree only.
    for c in changes {
        let target = worktree_target_path(&repo_root_can, &worktree_root_can, &c.path)?;
        atomic_write(&target, &c.new_content)?;
    }

    let start = std::time::Instant::now();
    let mut commands_run: Vec<serde_json::Value> = Vec::new();
    let mut ok = true;

    let mut run_and_record = |cmd: &str| -> anyhow::Result<bool> {
        ensure_command_allowed(security, cmd)?;
        let t0 = std::time::Instant::now();
        let out = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", cmd])
                .current_dir(&worktree_root_can)
                .output()?
        } else {
            Command::new("sh")
                .args(["-c", cmd])
                .current_dir(&worktree_root_can)
                .output()?
        };
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        commands_run.push(serde_json::json!({
            "command": cmd,
            "ok": out.status.success(),
            "elapsed_ms": t0.elapsed().as_millis() as u64,
            "stdout_tail": tail(&stdout, 4000),
            "stderr_tail": tail(&stderr, 4000)
        }));
        Ok(out.status.success())
    };

    if validation_mode == "full_only" {
        for cmd in fallback {
            if !run_and_record(cmd)? {
                ok = false;
                break;
            }
        }
    } else if targeted.is_empty() {
        for cmd in fallback {
            if !run_and_record(cmd)? {
                ok = false;
                break;
            }
        }
    } else {
        for cmd in targeted {
            if !run_and_record(cmd)? {
                ok = false;
                break;
            }
        }
        if !ok {
            ok = true;
            for cmd in fallback {
                if !run_and_record(cmd)? {
                    ok = false;
                    break;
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
        "strategy": "git_worktree",
        "worktree_path": worktree_root_can.to_string_lossy(),
        "validation_mode": validation_mode,
        "elapsed_ms": start.elapsed().as_millis() as u64,
        "files": changes.iter().map(|c| c.path.clone()).collect::<Vec<_>>(),
        "commands": commands_run.clone()
    });
    let apply_json_str = serde_json::to_string(&apply_json).unwrap_or_else(|_| "{}".to_string());

    if !ok {
        crate::app_core::selfmod_inventory::update_plan_status_from_config(
            config,
            &plan.plan_id,
            "rolled_back",
            &apply_json_str,
        )
        .await?;

        let diagnostics = validation_diagnostics_from_commands(&commands_run, include_warnings);

        return Err(anyhow::anyhow!(
            "Validation failed in git worktree; main repo unchanged. plan_id={}\nWorktree kept at: {}\n\n{}\n\nAction: re-run selfmod_plan with corrected changes.",
            plan.plan_id,
            worktree_root_can.display(),
            diagnostics
        ));
    }

    // Re-check staleness right before applying to main repo (defensive).
    for c in changes {
        let p = validate_path(&c.path, security)?;
        let current_hash = if p.exists() {
            let current = std::fs::read_to_string(&p).unwrap_or_default();
            compute_hash(&current)
        } else {
            String::new()
        };
        if current_hash != c.old_hash {
            return Err(anyhow::anyhow!(
                "Stale plan: {} changed during validation (expected old_hash={}, got={}). Re-run selfmod_plan.",
                c.path,
                c.old_hash,
                current_hash
            ));
        }
    }

    for c in changes {
        let p = validate_path(&c.path, security)?;
        atomic_write(&p, &c.new_content)?;
    }

    crate::app_core::selfmod_inventory::update_plan_status_from_config(
        config,
        &plan.plan_id,
        "applied",
        &apply_json_str,
    )
    .await?;

    // Cleanup worktree on success (best-effort; still report if it fails).
    let (rm_ok, rm_out, rm_err) = run_git(
        &repo_root_can,
        &[
            "worktree",
            "remove",
            "--force",
            worktree_root_can.to_string_lossy().as_ref(),
        ],
    )?;
    if !rm_ok {
        return Ok(format!(
            "Selfmod applied successfully: {} (elapsed {} ms)\nWarning: failed to remove git worktree at {}.\n{}\n{}",
            plan.plan_id,
            start.elapsed().as_millis(),
            worktree_root_can.display(),
            rm_err,
            rm_out
        ));
    }
    let _ = std::fs::remove_dir_all(&worktree_root_can);

    Ok(format!(
        "Selfmod applied successfully: {} (elapsed {} ms)",
        plan.plan_id,
        start.elapsed().as_millis()
    ))
}

fn run_git(repo_root: &std::path::Path, args: &[&str]) -> anyhow::Result<(bool, String, String)> {
    let out = Command::new("git").args(args).current_dir(repo_root).output();
    let out = match out {
        Ok(o) => o,
        Err(e) => {
            anyhow::bail!("Failed to run git: {}", e);
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    Ok((out.status.success(), stdout, stderr))
}

fn validation_diagnostics_from_commands(
    commands: &[serde_json::Value],
    include_warnings: bool,
) -> String {
    commands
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
        .join("\n\n")
}

fn worktree_target_path(
    repo_root: &std::path::Path,
    worktree_root: &std::path::Path,
    change_path: &str,
) -> anyhow::Result<std::path::PathBuf> {
    let p = std::path::Path::new(change_path);
    let rel = if p.is_absolute() {
        if !p.starts_with(repo_root) {
            anyhow::bail!(
                "Change path must be inside repo root for git_worktree strategy: {}",
                change_path
            );
        }
        p.strip_prefix(repo_root)
            .map_err(|_| anyhow::anyhow!("Invalid change path: {}", change_path))?
            .to_path_buf()
    } else {
        p.to_path_buf()
    };

    lexical_resolve_under(worktree_root, &rel)
}

fn lexical_resolve_under(
    base: &std::path::Path,
    rel: &std::path::Path,
) -> anyhow::Result<std::path::PathBuf> {
    use std::path::Component;

    if rel.is_absolute() {
        anyhow::bail!("Internal error: expected relative path, got {}", rel.display());
    }

    let base_components = base.components().count();
    let mut out = base.to_path_buf();

    for c in rel.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(seg) => out.push(seg),
            Component::ParentDir => {
                let popped = out.pop();
                if !popped || out.components().count() < base_components {
                    anyhow::bail!(
                        "Change path escapes worktree root: {}",
                        rel.to_string_lossy()
                    );
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                anyhow::bail!("Invalid change path component: {}", rel.display());
            }
        }
    }

    if !out.starts_with(base) {
        anyhow::bail!(
            "Change path escapes worktree root: {}",
            rel.to_string_lossy()
        );
    }
    Ok(out)
}
