pub struct GitLogTool;
#[async_trait]
impl Tool for GitLogTool {
    fn name(&self) -> &str { "git_log" }
    fn description(&self) -> &str { "Show git commit log. Returns commit hash, author, date, and subject for recent commits." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Repository root. Defaults to current working directory." },
                "max_count": { "type": "integer", "description": "Maximum commits to show (default 20)." },
                "branch": { "type": "string", "description": "Branch or ref to log (default HEAD)." },
                "files": { "type": "array", "items": { "type": "string" }, "description": "Limit log to commits touching these files." },
                "oneline": { "type": "boolean", "description": "If true, one line per commit (default true)." }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let root = validate_path(path_str, security)?;
        let max = args["max_count"].as_u64().unwrap_or(20).clamp(1, 200);
        let oneline = args["oneline"].as_bool().unwrap_or(true);

        let mut cmd_args = vec![
            "-C".to_string(), root.to_string_lossy().to_string(),
            "log".to_string(),
            format!("-n{}", max),
        ];
        if oneline {
            cmd_args.push("--pretty=format:%h %ad %s (%an)".to_string());
            cmd_args.push("--date=short".to_string());
        } else {
            cmd_args.push("--pretty=medium".to_string());
        }
        if let Some(branch) = args["branch"].as_str() { cmd_args.push(branch.to_string()); }
        if let Some(files) = args["files"].as_array() {
            cmd_args.push("--".to_string());
            for f in files { if let Some(s) = f.as_str() { cmd_args.push(s.to_string()); } }
        }

        let out = Command::new("git").args(&cmd_args).output()?;
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        if !out.status.success() {
            return Err(anyhow::anyhow!("git log failed: {}", stderr.trim()));
        }
        Ok(if stdout.trim().is_empty() { "No commits found.".to_string() } else { stdout })
    }
}

