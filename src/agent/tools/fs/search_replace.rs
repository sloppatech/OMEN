pub struct SearchReplaceTool {
    pub tracker: Arc<parking_lot::Mutex<ReadTracker>>,
}
#[async_trait]
impl Tool for SearchReplaceTool {
    fn name(&self) -> &str { "search_replace" }
    fn description(&self) -> &str { "Apply an Aider-style SEARCH/REPLACE edit to a file. Tries multiple normalization strategies (strip blank lines, relative indentation) and can apply edits even when the file has drifted slightly from the search block." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": { 
                "path": { 
                    "type": "string", 
                    "description": "The path to the file to edit." 
                },
                "search": { 
                    "type": "string", 
                    "description": "The block of text to find in the file. Include enough surrounding context to make it unique." 
                },
                "replace": { 
                    "type": "string", 
                    "description": "The block of text to replace the search block with." 
                },
                "require_unique": {
                    "type": "boolean",
                    "description": "If true, refuse to apply when the search block matches multiple locations. Defaults to true."
                },
                "fuzzy_threshold": {
                    "type": "number",
                    "description": "Fuzzy match threshold (0.5–0.99). Defaults to 0.88."
                }
            },
            "required": ["path", "search", "replace"]
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let origin = args
            .get("__omen_tool_origin")
            .and_then(|v| v.as_str())
            .unwrap_or("agent");
        if config.selfmod.enabled && origin == "agent" && !security.session_allow_unsafe_selfmod {
            return Err(anyhow::anyhow!(
                "Self-modification gating is enabled for agent edits. Use `selfmod_plan` + `selfmod_apply` instead of `search_replace`, or enable the session escape hatch in Security Settings."
            ));
        }
        let path_str = args["path"].as_str().ok_or_else(|| anyhow::anyhow!("Missing path"))?;
        let search = args["search"].as_str().ok_or_else(|| anyhow::anyhow!("Missing search block"))?;
        let replace = args["replace"].as_str().ok_or_else(|| anyhow::anyhow!("Missing replace block"))?;
        let require_unique = args["require_unique"].as_bool().unwrap_or(true);
        let fuzzy_threshold = args["fuzzy_threshold"].as_f64().unwrap_or(0.88) as f32;
        
        let path = validate_path(path_str, security)?;
        let content = fs::read_to_string(&path)?;

        // Staleness check
        let stale_warning = {
            let tracker = self.tracker.lock();
            tracker.check_stale(path_str, &content)
        };

        let res = crate::agent::search_replace::flexible_search_replace(
            &content,
            search,
            replace,
            require_unique,
            fuzzy_threshold,
        )?;

        let Some(new_content) = res else {
            return Err(anyhow::anyhow!(
                "Could not apply search/replace. Try adding more surrounding context, or set require_unique=false if appropriate."
            ));
        };

        if new_content == content {
            return Ok(format!("No changes needed in {}", path_str));
        }

        // Atomic write
        let tmp_path = path.with_extension(format!("{}.tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("tmp")));
        {
            use std::io::Write;
            let mut file = fs::File::create(&tmp_path)?;
            file.write_all(new_content.as_bytes())?;
            file.sync_all()?;
        }
        fs::rename(&tmp_path, &path)?;

        // Record the write
        {
            let mut tracker = self.tracker.lock();
            tracker.record_write(path_str, &new_content);
        }

        let prefix = stale_warning.unwrap_or_default();
        Ok(format!("{}Successfully applied search/replace to {}", prefix, path_str))
    }
}
