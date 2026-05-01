pub struct LsTool;
#[async_trait]
impl Tool for LsTool {
    fn name(&self) -> &str { "ls" }
    fn description(&self) -> &str { "List files and subdirectories in a given directory path. Use this to explore the project structure." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": { 
                "path": { 
                    "type": "string", 
                    "description": "The directory path to list (e.g., '.', './src'). Defaults to '.'." 
                } 
            },
            "required": []
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let path = validate_path(path_str, security)?;
        let mut result = String::new();
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let name = entry.file_name().to_string_lossy().to_string();
                let kind = if entry.path().is_dir() { "DIR" } else { "FILE" };
                result.push_str(&format!("[{}] {}\n", kind, name));
            }
        }
        if result.is_empty() { return Ok("Empty or inaccessible directory.".into()); }
        Ok(result)
    }
}

