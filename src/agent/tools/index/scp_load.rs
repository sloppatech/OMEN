pub struct ScpLoadTool;

#[async_trait]
impl Tool for ScpLoadTool {
    fn name(&self) -> &str { "scp_load" }

    fn description(&self) -> &str {
        "Load a previously-built Structured Context Package (SCP) by hash (or explicit path) and render it as: summary | json | prompt. Use this to replay context without recomputing."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "hash": { "type": "string", "description": "SCP hash to load (expects {output_dir}/{hash}.json)." },
                "path": { "type": "string", "description": "Explicit SCP JSON path to load (overrides hash if provided)." },
                "output_dir": { "type": "string", "description": "Directory to search for {hash}.json. Defaults to './SCP'." },
                "mode": { "type": "string", "description": "summary | json | prompt. Defaults to summary." }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let mode = args["mode"].as_str().unwrap_or("summary").to_ascii_lowercase();
        let output_dir_str = args["output_dir"].as_str().unwrap_or("./SCP");

        let scp_path = if let Some(p) = args["path"].as_str() {
            validate_path(p, security)?
        } else if let Some(hash) = args["hash"].as_str() {
            let out_dir = validate_path(output_dir_str, security)?;
            out_dir.join(format!("{}.json", hash))
        } else {
            return Err(anyhow::anyhow!("Provide either 'hash' or 'path'"));
        };

        if !scp_path.exists() {
            return Err(anyhow::anyhow!("SCP file not found: {}", scp_path.display()));
        }

        let text = fs::read_to_string(&scp_path)?;
        if mode == "json" {
            return Ok(text);
        }

        let val: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| anyhow::anyhow!("Failed to parse SCP JSON: {}", e))?;

        if mode == "prompt" {
            return Ok(render_scp_as_prompt(&val));
        }

        Ok(render_scp_summary(&scp_path, &val))
    }
}

fn render_scp_summary(path: &std::path::Path, val: &serde_json::Value) -> String {
    let hash = val["hash"].as_str().unwrap_or("unknown");
    let rep = val["representation"].as_str().unwrap_or("unknown");
    let items = val["items"].as_array().map(|a| a.len()).unwrap_or(0);
    let total_tokens = val["stats"]["total_tokens_est"].as_u64().unwrap_or(0);
    let supplement_blocks = val["stats"]["supplement_blocks"].as_u64().unwrap_or(0);

    let mut out = String::new();
    out.push_str(&format!("SCP {}\n", hash));
    out.push_str(&format!("Path: {}\n", path.display()));
    out.push_str(&format!("Representation: {}\n", rep));
    out.push_str(&format!("Items: {}\n", items));
    if supplement_blocks > 0 {
        out.push_str(&format!("Supplements: {}\n", supplement_blocks));
    }
    if total_tokens > 0 {
        out.push_str(&format!("Tokens(est): {}\n", total_tokens));
    }
    out.push('\n');

    if let Some(opts) = val.get("options") {
        out.push_str("Options:\n");
        out.push_str(&format!("{}\n\n", opts));
    }

    if let Some(supps) = val.get("supplements").and_then(|s| s.as_array()) {
        if !supps.is_empty() {
            out.push_str("Supplement blocks:\n");
            for s in supps.iter().take(50) {
                let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown");
                let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("untitled");
                let provider = s.get("provider").and_then(|v| v.as_str()).unwrap_or("unknown");
                out.push_str(&format!("- [{}] {} ({})\n", kind, title, provider));
            }
            out.push('\n');
        }
    }

    if let Some(items) = val["items"].as_array() {
        out.push_str("Files:\n");
        for item in items {
            let p = item["meta"]["path"].as_str().unwrap_or("unknown");
            let ext = item["meta"]["ext"].as_str().unwrap_or("");
            let truncated = item["meta"]["code_truncated"].as_bool().unwrap_or(false);
            out.push_str(&format!("- {}{}{}\n", p, if ext.is_empty() { "" } else { " ." }, ext));
            if let Some(t) = item["meta"]["code_tokens_est"].as_u64() {
                out.push_str(&format!("  code tokens(est): {}\n", t));
            }
            if let Some(t) = item["meta"]["ast_tokens_est"].as_u64() {
                out.push_str(&format!("  ast tokens(est): {}\n", t));
            }
            if truncated {
                out.push_str("  (code truncated)\n");
            }
            if item["body"].get("ast_nit").is_some() {
                out.push_str("  (has ast_nit)\n");
            }
        }
    }

    out
}

fn render_scp_as_prompt(val: &serde_json::Value) -> String {
    let mut out = String::new();
    out.push_str("<scp>\n");
    out.push_str("note: Retrieved context for internal use. Do NOT paste large chunks into the user-visible answer unless explicitly asked.\n");
    out.push_str(&format!(
        "hash: {}\nrepresentation: {}\n",
        val["hash"].as_str().unwrap_or("unknown"),
        val["representation"].as_str().unwrap_or("unknown")
    ));
    if let Some(t) = val["stats"]["total_tokens_est"].as_u64() {
        out.push_str(&format!("tokens_est: {}\n", t));
    }
    out.push('\n');

    if let Some(supps) = val.get("supplements").and_then(|s| s.as_array()) {
        for s in supps {
            let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("supplement");
            let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("Supplement");
            let provider = s.get("provider").and_then(|v| v.as_str()).unwrap_or("unknown");
            let text = s.get("text").and_then(|v| v.as_str()).unwrap_or("");
            out.push_str(&format!("## {} [{}] ({})\n", title, kind, provider));
            out.push_str("```text\n");
            out.push_str(text);
            out.push_str("\n```\n\n");
        }
    }

    if let Some(items) = val["items"].as_array() {
        for item in items {
            let path = item["meta"]["path"].as_str().unwrap_or("unknown");
            out.push_str(&format!("# {}\n", path));
            if let Some(t) = item["meta"]["code_tokens_est"].as_u64() {
                out.push_str(&format!("(code tokens est: {})\n", t));
            }
            if let Some(t) = item["meta"]["ast_tokens_est"].as_u64() {
                out.push_str(&format!("(ast tokens est: {})\n", t));
            }

            if let Some(code) = item["body"]["code"].as_str() {
                out.push_str("```code\n");
                out.push_str(code);
                out.push_str("\n```\n");
            }
            if let Some(ast) = item["body"]["ast_nit"].as_str() {
                out.push_str("```ast-nit\n");
                out.push_str(ast);
                out.push_str("\n```\n");
            }
            out.push('\n');
        }
    }

    out.push_str("</scp>\n");
    out
}
