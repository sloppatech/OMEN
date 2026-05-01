pub struct GrepFilesTool;
#[async_trait]
impl Tool for GrepFilesTool {
    fn name(&self) -> &str { "grep_files" }
    fn description(&self) -> &str {
        "Search file contents with a regex pattern. Returns matching lines with file paths and \
         line numbers. Use this to FIND code or strings — do NOT use search_replace for discovery. \
         Respects .gitignore. Optional: filter by file glob (e.g. '*.rs'), limit results, add \
         context lines, or make the pattern case-insensitive."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "Regex pattern to search for."
                },
                "path": {
                    "type": "string",
                    "description": "Directory or file to search in. Defaults to current working directory."
                },
                "glob": {
                    "type": "string",
                    "description": "Glob to filter files, e.g. '*.rs' or 'src/**/*.toml'. Optional."
                },
                "case_insensitive": {
                    "type": "boolean",
                    "description": "If true, match case-insensitively. Defaults to false."
                },
                "context_lines": {
                    "type": "integer",
                    "description": "Lines of context before and after each match. Defaults to 0."
                },
                "max_results": {
                    "type": "integer",
                    "description": "Max matching lines to return. Defaults to 50."
                }
            },
            "required": ["pattern"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let pattern        = args["pattern"].as_str().ok_or_else(|| anyhow::anyhow!("Missing pattern"))?;
        let path_str       = args["path"].as_str().unwrap_or(".");
        let glob_filter    = args["glob"].as_str();
        let case_insensitive = args["case_insensitive"].as_bool().unwrap_or(false);
        let context_lines  = args["context_lines"].as_u64().unwrap_or(0).clamp(0, 10) as usize;
        let max_results    = args["max_results"].as_u64().unwrap_or(50).clamp(1, 500) as usize;

        let root = validate_path(path_str, security)?;

        let re = regex::RegexBuilder::new(pattern)
            .case_insensitive(case_insensitive)
            .build()
            .map_err(|e| anyhow::anyhow!("Invalid regex: {}", e))?;

        let mut builder = ignore::WalkBuilder::new(&root);
        builder.standard_filters(true);
        if let Some(glob) = glob_filter {
            let mut ob = ignore::overrides::OverrideBuilder::new(&root);
            ob.add(glob).map_err(|e| anyhow::anyhow!("Invalid glob: {}", e))?;
            builder.overrides(ob.build()?);
        }

        let mut lines_out: Vec<String> = Vec::new();
        let mut total = 0usize;
        let mut done = false;

        for entry in builder.build() {
            if done { break; }
            let entry = match entry { Ok(e) => e, Err(_) => continue };
            if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) { continue; }

            let path = entry.path();
            let content = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => continue, // skip binary / unreadable
            };
            let file_lines: Vec<&str> = content.lines().collect();
            let rel = path.strip_prefix(&root).unwrap_or(path).to_string_lossy();

            for (i, line) in file_lines.iter().enumerate() {
                if !re.is_match(line) { continue; }
                total += 1;

                if context_lines == 0 {
                    lines_out.push(format!("{}:{}: {}", rel, i + 1, line.trim_end()));
                } else {
                    let start = i.saturating_sub(context_lines);
                    let end   = (i + context_lines + 1).min(file_lines.len());
                    // separator between match blocks
                    if !lines_out.is_empty() { lines_out.push("--".to_string()); }
                    for (j, ctx) in file_lines[start..end].iter().enumerate() {
                        let lnum   = start + j + 1;
                        let marker = if lnum == i + 1 { '>' } else { ' ' };
                        lines_out.push(format!("{}{}: {}: {}", rel, marker, lnum, ctx.trim_end()));
                    }
                }

                if total >= max_results {
                    lines_out.push(format!("... (stopped at {} matches)", max_results));
                    done = true;
                    break;
                }
            }
        }

        if lines_out.is_empty() {
            Ok(format!("No matches for pattern {:?}", pattern))
        } else {
            Ok(lines_out.join("\n"))
        }
    }
}

