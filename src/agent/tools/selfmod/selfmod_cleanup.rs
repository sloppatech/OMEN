pub struct SelfModCleanupTool;

#[async_trait]
impl Tool for SelfModCleanupTool {
    fn name(&self) -> &str { "selfmod_cleanup" }

    fn description(&self) -> &str {
        "Clean up kept selfmod git worktrees under `.omen/selfmod-worktrees/*` and run `git worktree prune`. Use this after failed `selfmod_apply` with strategy=git_worktree."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "plan_id": { "type": "string", "description": "If set, only clean `.omen/selfmod-worktrees/<plan_id>`." },
                "dry_run": { "type": "boolean", "description": "If true (default), only list what would be removed." },
                "path": { "type": "string", "description": "Repository root. Defaults to current working directory." }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let dry_run = args.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(true);
        let plan_id = args.get("plan_id").and_then(|v| v.as_str()).map(|s| s.to_string());
        let path_str = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        let repo_root = validate_path(path_str, security)?;
        let repo_root_can = repo_root.canonicalize().unwrap_or(repo_root.clone());

        // Identify candidate worktrees from git.
        let worktrees = git_worktrees_under_selfmod(&repo_root_can)?;
        let mut targets: Vec<std::path::PathBuf> = worktrees
            .into_iter()
            .filter(|p| {
                if let Some(ref id) = plan_id {
                    p.file_name()
                        .and_then(|s| s.to_str())
                        .is_some_and(|n| n == id)
                } else {
                    true
                }
            })
            .collect();
        targets.sort();
        targets.dedup();

        let selfmod_root = repo_root_can.join(".omen").join("selfmod-worktrees");
        let mut leftover_dirs: Vec<std::path::PathBuf> = Vec::new();
        if selfmod_root.exists() {
            if let Ok(rd) = std::fs::read_dir(&selfmod_root) {
                for e in rd.flatten() {
                    let p = e.path();
                    if !p.is_dir() {
                        continue;
                    }
                    if let Some(ref id) = plan_id {
                        if p.file_name()
                            .and_then(|s| s.to_str())
                            .is_some_and(|n| n != id)
                        {
                            continue;
                        }
                    }
                    if !targets.iter().any(|t| t == &p) {
                        leftover_dirs.push(p);
                    }
                }
            }
        }
        leftover_dirs.sort();
        leftover_dirs.dedup();

        if dry_run {
            let mut out = String::new();
            out.push_str("selfmod_cleanup (dry_run)\n");
            out.push_str(&format!("- repo: {}\n", repo_root_can.display()));
            if let Some(id) = &plan_id {
                out.push_str(&format!("- plan_id: {}\n", id));
            }
            out.push_str("- worktrees_to_remove:\n");
            if targets.is_empty() {
                out.push_str("  - (none)\n");
            } else {
                for t in &targets {
                    out.push_str(&format!("  - {}\n", t.display()));
                }
            }
            out.push_str("- leftover_dirs_to_remove:\n");
            if leftover_dirs.is_empty() {
                out.push_str("  - (none)\n");
            } else {
                for d in &leftover_dirs {
                    out.push_str(&format!("  - {}\n", d.display()));
                }
            }
            out.push_str("\nRun with dry_run=false to perform cleanup.\n");
            return Ok(out);
        }

        let mut removed_worktrees = 0usize;
        let mut removed_dirs = 0usize;
        let mut failures: Vec<String> = Vec::new();

        for t in &targets {
            let (ok, _stdout, stderr) = run_git(
                &repo_root_can,
                &[
                    "worktree",
                    "remove",
                    "--force",
                    t.to_string_lossy().as_ref(),
                ],
            )?;
            if ok {
                removed_worktrees += 1;
            } else {
                failures.push(format!(
                    "git worktree remove failed for {}: {}",
                    t.display(),
                    stderr.trim()
                ));
            }
        }

        // Prune (best-effort).
        let (prune_ok, _stdout, prune_err) = run_git(&repo_root_can, &["worktree", "prune"])?;
        if !prune_ok {
            failures.push(format!("git worktree prune failed: {}", prune_err.trim()));
        }

        // Remove leftover dirs on disk.
        for d in &leftover_dirs {
            if let Err(e) = std::fs::remove_dir_all(d) {
                failures.push(format!("remove_dir_all failed for {}: {}", d.display(), e));
            } else {
                removed_dirs += 1;
            }
        }

        let mut out = String::new();
        out.push_str("selfmod_cleanup complete\n");
        out.push_str(&format!("- removed_worktrees: {}\n", removed_worktrees));
        out.push_str(&format!("- removed_dirs: {}\n", removed_dirs));
        if !failures.is_empty() {
            out.push_str("- failures:\n");
            for f in failures {
                out.push_str(&format!("  - {}\n", f));
            }
        }
        Ok(out)
    }
}

fn git_worktrees_under_selfmod(repo_root: &std::path::Path) -> anyhow::Result<Vec<std::path::PathBuf>> {
    let out = Command::new("git")
        .args(["-C", &repo_root.to_string_lossy(), "worktree", "list", "--porcelain"])
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        anyhow::bail!("git worktree list failed: {}", stderr.trim());
    }

    let prefix = repo_root.join(".omen").join("selfmod-worktrees");
    let mut worktrees: Vec<std::path::PathBuf> = Vec::new();
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("worktree ") else { continue };
        let p = std::path::PathBuf::from(rest.trim());
        let p_can = p.canonicalize().unwrap_or(p);
        if p_can.starts_with(&prefix) {
            worktrees.push(p_can);
        }
    }
    Ok(worktrees)
}

#[cfg(test)]
mod selfmod_cleanup_tests {
    use super::*;

    fn permissive_security() -> SecurityConfig {
        SecurityConfig {
            allowed_commands: vec![],
            require_confirmation: false,
            restrict_to_cwd: false,
            session_allowed_commands: Vec::new(),
            session_allowed_tools: Vec::new(),
            session_allow_unsafe_selfmod: false,
            max_steps: 50,
        }
    }

    fn git_init_repo(dir: &std::path::Path) {
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "omen@example.com"])
            .current_dir(dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.name", "OMEN"])
            .current_dir(dir)
            .output()
            .unwrap();
    }

    #[tokio::test]
    async fn selfmod_cleanup_removes_selfmod_worktree() {
        let sec = permissive_security();
        let repo_dir = std::env::temp_dir().join(format!("omen_cleanup_repo_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo_dir).unwrap();
        git_init_repo(&repo_dir);
        std::fs::write(repo_dir.join("a.txt"), "hi\n").unwrap();
        std::process::Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(&repo_dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(&repo_dir)
            .output()
            .unwrap();

        let plan_id = uuid::Uuid::new_v4().to_string();
        let wt_dir = repo_dir
            .join(".omen")
            .join("selfmod-worktrees")
            .join(&plan_id);
        std::fs::create_dir_all(wt_dir.parent().unwrap()).unwrap();
        let out = std::process::Command::new("git")
            .args([
                "-C",
                &repo_dir.to_string_lossy(),
                "worktree",
                "add",
                "--detach",
                wt_dir.to_string_lossy().as_ref(),
                "HEAD",
            ])
            .output()
            .unwrap();
        assert!(out.status.success());
        assert!(wt_dir.exists());

        let tool = SelfModCleanupTool;
        let dry = tool
            .execute(
                serde_json::json!({ "path": repo_dir.to_string_lossy(), "dry_run": true }),
                &sec,
                &Config::default(),
            )
            .await
            .unwrap();
        assert!(dry.contains(&plan_id));
        assert!(wt_dir.exists());

        let out = tool
            .execute(
                serde_json::json!({ "path": repo_dir.to_string_lossy(), "dry_run": false, "plan_id": plan_id }),
                &sec,
                &Config::default(),
            )
            .await
            .unwrap();
        assert!(out.contains("removed_worktrees: 1"));
        assert!(!wt_dir.exists());
    }
}

