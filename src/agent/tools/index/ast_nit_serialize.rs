pub struct AstNitSerializeTool;

#[async_trait]
impl Tool for AstNitSerializeTool {
    fn name(&self) -> &str { "ast_nit_serialize" }

    fn description(&self) -> &str {
        "Serialize a Rust source file into a compact, deterministic AST string (AST(NIT)-inspired) suitable for LLM context. This can reduce token pressure vs raw code while preserving key lexical details (identifiers/literals)."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path to a Rust source file." },
                "symbol": { "type": "string", "description": "Optional symbol name (fn/struct/enum/trait) to serialize only that symbol's snippet." },
                "start_line": { "type": "integer", "description": "Optional 1-based start line to serialize only a line range snippet." },
                "end_line": { "type": "integer", "description": "Optional 1-based end line (inclusive) for line range snippet." },
                "include_unnamed": { "type": "boolean", "description": "Include unnamed punctuation nodes (default false)." },
                "max_nodes": { "type": "integer", "description": "Max nodes before truncation (default 50000)." },
                "max_output_chars": { "type": "integer", "description": "Max output chars before truncation (default 200000)." },
                "max_leaf_text_len": { "type": "integer", "description": "Max captured identifier/literal length (default 80)." }
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing required field: path"))?;

        let path = validate_path(path_str, security)?;
        if !path.exists() {
            return Err(anyhow::anyhow!("File not found: {}", path.display()));
        }

        let symbol = args["symbol"].as_str().map(|s| s.to_string());
        let start_line = args["start_line"].as_u64().map(|n| n as usize);
        let end_line = args["end_line"].as_u64().map(|n| n as usize);

        let include_unnamed = args["include_unnamed"].as_bool().unwrap_or(false);
        let max_nodes = args["max_nodes"].as_u64().unwrap_or(50_000) as usize;
        let max_output_chars = args["max_output_chars"].as_u64().unwrap_or(200_000) as usize;
        let max_leaf_text_len = args["max_leaf_text_len"].as_u64().unwrap_or(80) as usize;

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "rs" {
            return Err(anyhow::anyhow!(
                "Unsupported file type: .{} (only .rs is currently supported)",
                ext
            ));
        }

        let source = fs::read_to_string(&path)?;
        let snippet_source = if let Some(sym) = symbol.as_ref() {
            let tags = crate::indexer::extract_tags(&path, &source).unwrap_or_default();
            let tag = tags.into_iter().find(|t| t.name == *sym);
            if let Some(t) = tag {
                extract_line_range(&source, t.line, t.end_line)
            } else {
                return Err(anyhow::anyhow!("Symbol not found: {}", sym));
            }
        } else if let (Some(s), Some(e)) = (start_line, end_line) {
            extract_line_range(&source, s, e)
        } else {
            source.clone()
        };

        let (serialized, stats) = crate::indexer::serialize_rust_ast_nit(
            &snippet_source,
            crate::indexer::AstNitOptions {
                include_unnamed,
                max_nodes,
                max_output_chars,
                max_leaf_text_len,
            },
        )?;

        let mut out = String::new();
        out.push_str(&format!(
            "ast_nit_serialize: {} (include_unnamed={}, nodes_emitted={}, truncated_by_nodes={}, truncated_by_chars={})\n",
            path.display(),
            include_unnamed,
            stats.nodes_emitted,
            stats.truncated_by_nodes,
            stats.truncated_by_chars,
        ));
        if let Some(sym) = symbol.as_ref() {
            out.push_str(&format!("scope: symbol={}\n", sym));
        } else if start_line.is_some() || end_line.is_some() {
            out.push_str(&format!(
                "scope: lines={}..={}\n",
                start_line.unwrap_or(1),
                end_line.unwrap_or(source.lines().count().max(1))
            ));
        } else {
            out.push_str("scope: full_file\n");
        }
        out.push('\n');
        out.push_str("```ast-nit\n");
        out.push_str(&serialized);
        out.push_str("\n```\n");
        Ok(out)
    }
}

fn extract_line_range(source: &str, start_line: usize, end_line: usize) -> String {
    let start_line = start_line.max(1);
    let end_line = end_line.max(start_line);
    let lines: Vec<&str> = source.lines().collect();
    if lines.is_empty() {
        return String::new();
    }
    let start_idx = (start_line - 1).min(lines.len() - 1);
    let end_idx = (end_line - 1).min(lines.len() - 1);
    lines[start_idx..=end_idx].join("\n")
}
