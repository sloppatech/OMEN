pub struct GitDiffTool;
#[async_trait]
impl Tool for GitDiffTool {
    fn name(&self) -> &str { "git_diff" }
    fn description(&self) -> &str { "Show git diff for the working tree or a specific commit/range. Use `staged=true` to see staged changes. Optionally limit to specific files." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Repository root. Defaults to current working directory." },
                "staged": { "type": "boolean", "description": "If true, show staged (cached) diff. Default false." },
                "commit": { "type": "string", "description": "Commit or range (e.g. HEAD~1, main..feature). Optional." },
                "files": { "type": "array", "items": { "type": "string" }, "description": "Limit diff to these files. Optional." },
                "context_lines": { "type": "integer", "description": "Lines of context (default 3)." }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let root = validate_path(path_str, security)?;
        let staged = args["staged"].as_bool().unwrap_or(false);
        let context = args["context_lines"].as_u64().unwrap_or(3);

        let mut cmd_args = vec![
            "-C".to_string(), root.to_string_lossy().to_string(),
            "diff".to_string(),
            format!("-U{}", context),
        ];
        if staged { cmd_args.push("--cached".to_string()); }
        if let Some(commit) = args["commit"].as_str() { cmd_args.push(commit.to_string()); }
        if let Some(files) = args["files"].as_array() {
            cmd_args.push("--".to_string());
            for f in files {
                if let Some(s) = f.as_str() { cmd_args.push(s.to_string()); }
            }
        }

        let out = Command::new("git").args(&cmd_args).output()?;
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        if !out.status.success() {
            return Err(anyhow::anyhow!("git diff failed: {}", stderr.trim()));
        }
        Ok(if stdout.trim().is_empty() { "No differences.".to_string() } else { stdout })
    }
}

