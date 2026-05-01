pub struct FileAppendTool;
#[async_trait]
impl Tool for FileAppendTool {
    fn name(&self) -> &str { "append_file" }
    fn description(&self) -> &str {
        "Append content to the end of a file. Creates the file if it does not exist. \
         Use this when incrementally building a document — e.g. documenting one function \
         at a time — to avoid holding the entire accumulated output in context."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path to the file to append to. Can be absolute or relative to current working directory."
                },
                "content": {
                    "type": "string",
                    "description": "The content to append to the file."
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
                "Self-modification gating is enabled for agent edits. Use `selfmod_plan` + `selfmod_apply` instead of `append_file`, or enable the session escape hatch in Security Settings."
            ));
        }
        let path_str = args["path"].as_str().ok_or_else(|| anyhow::anyhow!("Missing path"))?;
        let content = args["content"].as_str().ok_or_else(|| anyhow::anyhow!("Missing content"))?;
        let path = validate_path(path_str, security)?;
        let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
        use std::io::Write;
        file.write_all(content.as_bytes())?;
        Ok(format!("Appended {} bytes to {}", content.len(), path_str))
    }
}
