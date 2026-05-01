pub struct GitStatusTool;
#[async_trait]
impl Tool for GitStatusTool {
    fn name(&self) -> &str { "git_status" }
    fn description(&self) -> &str { "Show the working tree status (staged, unstaged, untracked files). Equivalent to `git status --short`." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Repository root. Defaults to current working directory." }
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let root = validate_path(path_str, security)?;
        let out = Command::new("git")
            .args(["-C", &root.to_string_lossy(), "status", "--short", "--branch"])
            .output()?;
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        if !out.status.success() {
            return Err(anyhow::anyhow!("git status failed: {}", stderr.trim()));
        }
        Ok(if stdout.trim().is_empty() { "Working tree clean.".to_string() } else { stdout })
    }
}

