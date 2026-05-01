pub struct FileWriteTool {
    pub tracker: Arc<parking_lot::Mutex<ReadTracker>>,
}
#[async_trait]
impl Tool for FileWriteTool {
    fn name(&self) -> &str { "write_file" }
    fn description(&self) -> &str { "Write content to a file. Use this to create or update source code, configuration, or documentation files." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": { 
                "path": { 
                    "type": "string", 
                    "description": "The path to the file to write. Can be absolute or relative to current working directory." 
                },
                "content": { 
                    "type": "string", 
                    "description": "The full content to write to the file. Overwrites existing content." 
                }
            },
            "required": ["path", "content"]
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let origin = args
            .get("__omen_tool_origin")
            .and_then(|v| v.as_str())
            .unwrap_or("agent");
        if config.selfmod.enabled && origin == "agent" && !security.session_allow_unsafe_selfmod {
            return Err(anyhow::anyhow!(
                "Self-modification gating is enabled for agent edits. Use `selfmod_plan` + `selfmod_apply` instead of `write_file`, or enable the session escape hatch in Security Settings."
            ));
        }
        let path_str = args["path"].as_str().ok_or_else(|| anyhow::anyhow!("Missing path"))?;
        let content = args["content"].as_str().ok_or_else(|| anyhow::anyhow!("Missing content"))?;
        let path = validate_path(path_str, security)?;

        // Staleness check: if file exists and was previously read, check if it changed
        let stale_warning = if path.exists() {
            if let Ok(current) = fs::read_to_string(&path) {
                let tracker = self.tracker.lock();
                tracker.check_stale(path_str, &current)
            } else {
                None
            }
        } else {
            None
        };

        // Atomic write: write to temp file, fsync, then rename
        let tmp_path = path.with_extension(format!("{}.tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("tmp")));
        {
            use std::io::Write;
            let mut file = fs::File::create(&tmp_path)?;
            file.write_all(content.as_bytes())?;
            file.sync_all()?;
        }
        fs::rename(&tmp_path, &path)?;

        // Record the write in tracker
        {
            let mut tracker = self.tracker.lock();
            tracker.record_write(path_str, content);
        }

        let prefix = stale_warning.unwrap_or_default();
        Ok(format!("{}Successfully wrote to {}", prefix, path_str))
    }
}
