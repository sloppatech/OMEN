use crate::agent::tools::Tool;
use crate::agent::tools::{sanitize_surrogates, scan_for_injection};
use crate::config::{Config, SecurityConfig};
use crate::mcp::client::{MCPClient, McpToolInfo};
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

pub struct McpTool {
    pub server_name: String,
    pub mcp_tool: McpToolInfo,
    pub client: Arc<MCPClient>,
}

impl McpTool {
    pub fn qualified_name(&self) -> String {
        format!("{}/{}", self.server_name, self.mcp_tool.name)
    }
}

#[async_trait]
impl Tool for McpTool {
    fn name(&self) -> &str {
        &self.mcp_tool.name
    }

    fn description(&self) -> &str {
        self.mcp_tool.description.as_deref().unwrap_or("")
    }

    fn schema(&self) -> serde_json::Value {
        self.mcp_tool.input_schema.clone().unwrap_or_else(|| {
            serde_json::json!({
                "type": "object",
                "properties": {},
                "required": []
            })
        })
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        _security: &SecurityConfig,
        _config: &Config,
    ) -> Result<String> {
        let result = self
            .client
            .call_tool(&self.mcp_tool.name, args)
            .await
            .map_err(|e| anyhow::anyhow!("MCP tool error: {}", e))?;

        // Extract text content from the result
        let mut output = String::new();
        let mut is_error = false;

        if let Some(content_array) = result.get("content").and_then(|c| c.as_array()) {
            for item in content_array {
                let t = item.get("type").and_then(|t| t.as_str()).unwrap_or("");
                match t {
                    "text" => {
                        if let Some(text) = item.get("text").and_then(|t| t.as_str()) {
                            output.push_str(text);
                        }
                    }
                    "image" => {
                        let mime = item
                            .get("mimeType")
                            .and_then(|m| m.as_str())
                            .unwrap_or("image");
                        output.push_str(&format!("[Image: {}]", mime));
                    }
                    "resource" => {
                        let uri = item
                            .get("resource")
                            .and_then(|r| r.get("uri"))
                            .and_then(|u| u.as_str())
                            .unwrap_or("unknown");
                        output.push_str(&format!("[Resource: {}]", uri));
                    }
                    _ => {}
                }
            }
        }

        if let Some(err) = result.get("isError").and_then(|e| e.as_bool()) {
            is_error = err;
        }

        // Sanitize surrogates
        output = sanitize_surrogates(&output);

        // Scan for injection patterns
        if let Some(warning) = scan_for_injection(&output) {
            output = format!("{}{}", warning, output);
        }

        if is_error {
            Err(anyhow::anyhow!("{}", output))
        } else {
            Ok(output)
        }
    }
}
