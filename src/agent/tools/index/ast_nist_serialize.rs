/// Deprecated alias for `ast_nit_serialize`.
pub struct AstNistSerializeTool;

#[async_trait]
impl Tool for AstNistSerializeTool {
    fn name(&self) -> &str { "ast_nist_serialize" }

    fn description(&self) -> &str {
        "Deprecated alias for ast_nit_serialize. Serialize a Rust source file into a compact, deterministic AST string."
    }

    fn schema(&self) -> serde_json::Value {
        // Keep schema identical to ast_nit_serialize for drop-in usage.
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path to a Rust source file." },
                "include_unnamed": { "type": "boolean", "description": "Include unnamed punctuation nodes (default false)." },
                "max_nodes": { "type": "integer", "description": "Max nodes before truncation (default 50000)." },
                "max_output_chars": { "type": "integer", "description": "Max output chars before truncation (default 200000)." },
                "max_leaf_text_len": { "type": "integer", "description": "Max captured identifier/literal length (default 80)." }
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        // Delegate to the canonical tool implementation to keep behavior identical.
        let canonical = AstNitSerializeTool;
        canonical.execute(args, security, config).await
    }
}
