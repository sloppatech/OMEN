pub struct FileReadTool {
    pub tracker: Arc<parking_lot::Mutex<ReadTracker>>,
}

fn render_numbered_snippet(lines: &[&str], start: usize, end: usize, prefix: &str) -> String {
    let mut out = String::new();
    for idx in start..end.min(lines.len()) {
        out.push_str(&format!("{prefix}{:>5} | {}\n", idx + 1, lines[idx]));
    }
    out
}

fn generate_file_hybrid(path_str: &str, content: &str, query: Option<&str>) -> String {
    let map = generate_file_map(path_str, content);
    let lines: Vec<&str> = content.lines().collect();
    let snippet = if let Some(query) = query.filter(|q| !q.trim().is_empty()) {
        generate_file_focus(path_str, content, query, 6)
    } else if lines.is_empty() {
        format!("File hybrid: {}\n(empty file)\n", path_str)
    } else {
        let end = lines.len().min(20);
        format!(
            "File hybrid: {} — exact snippet (lines 1-{})\n{}",
            path_str,
            end,
            render_numbered_snippet(&lines, 0, end, "   ")
        )
    };

    format!("{map}\n\n--- exact snippets ---\n{snippet}")
}

fn generate_file_delta(
    path_str: &str,
    content: &str,
    basis: &crate::app_core::prompt_assembly::SeenFileBasis,
) -> String {
    let current_hash = crate::app_core::context_artifacts::hash_content(content);
    let basis_short = &basis.content_hash[..basis.content_hash.len().min(12)];
    let current_short = &current_hash[..current_hash.len().min(12)];

    if current_hash == basis.content_hash {
        return format!(
            "File delta: {}\nBasis: {}\nCurrent: {}\nStatus: unchanged since last seen version.\n",
            path_str, basis_short, current_short
        );
    }

    let old_lines: Vec<&str> = basis.content.lines().collect();
    let new_lines: Vec<&str> = content.lines().collect();

    let mut prefix = 0usize;
    while prefix < old_lines.len()
        && prefix < new_lines.len()
        && old_lines[prefix] == new_lines[prefix]
    {
        prefix += 1;
    }

    let mut old_suffix = old_lines.len();
    let mut new_suffix = new_lines.len();
    while old_suffix > prefix
        && new_suffix > prefix
        && old_lines[old_suffix - 1] == new_lines[new_suffix - 1]
    {
        old_suffix -= 1;
        new_suffix -= 1;
    }

    let old_ctx_start = prefix.saturating_sub(2);
    let new_ctx_start = prefix.saturating_sub(2);
    let old_ctx_end = (old_suffix + 2).min(old_lines.len());
    let new_ctx_end = (new_suffix + 2).min(new_lines.len());

    let mut out = format!(
        "File delta: {}\nBasis: {}\nCurrent: {}\nChanged region: old L{}-{} -> new L{}-{}\n",
        path_str,
        basis_short,
        current_short,
        old_ctx_start + 1,
        old_ctx_end.max(old_ctx_start + 1),
        new_ctx_start + 1,
        new_ctx_end.max(new_ctx_start + 1),
    );

    if old_ctx_start < old_ctx_end {
        out.push_str("\nPrevious:\n");
        out.push_str(&render_numbered_snippet(
            &old_lines,
            old_ctx_start,
            old_ctx_end,
            "- ",
        ));
    }

    if new_ctx_start < new_ctx_end {
        out.push_str("\nCurrent:\n");
        out.push_str(&render_numbered_snippet(
            &new_lines,
            new_ctx_start,
            new_ctx_end,
            "+ ",
        ));
    }

    out
}

fn finalize_file_view_result(
    tracker: &mut ReadTracker,
    path_str: &str,
    rendered: String,
    raw_content: &str,
    session_id: Option<&str>,
) -> Result<String> {
    match tracker.check_read(path_str, &rendered) {
        ReadResult::Fresh => {
            if let Some(sid) = session_id {
                crate::app_core::prompt_assembly::record_seen_file_basis(sid, path_str, raw_content);
            }

            let mut result = sanitize_surrogates(&rendered);
            if let Some(warning) = scan_for_injection(&result) {
                result = format!("{}{}", warning, result);
            }
            Ok(result)
        }
        ReadResult::Cached(n) => Ok(format!("(cached — file unchanged, read #{} this turn)", n)),
        ReadResult::Blocked(n) => Ok(format!(
            "BLOCKED: You've read {} {} times this turn with no changes. Stop re-reading and take action.\n\
             If selfmod_plan search_replace_blocks keep failing due to indentation, switch to unified_diff format instead.",
            path_str, n
        )),
    }
}

#[async_trait]
impl Tool for FileReadTool {
    fn name(&self) -> &str { "read_file" }
    fn description(&self) -> &str {
        "Read the content of a file from the filesystem. Supports optional start_line/end_line \
         range params (1-indexed) for large files — always read in chunks of ~100-200 lines for \
         files over 500 lines. The `view` param controls representation: `raw` (default, full \
         content), `map` (structural summary: symbols, line count, imports — much cheaper for \
         orientation), `focus` (lines near a query/symbol with context — requires `query` param), \
         `delta` (changes since the file was last seen in this session), and `hybrid` (map + exact \
         snippets). Prefer `map` for initial orientation, `focus` or `hybrid` for targeted \
         inspection, and `delta` when revisiting a file."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path to the file to read. Can be absolute or relative to current working directory."
                },
                "start_line": {
                    "type": "integer",
                    "description": "First line to read, 1-indexed (optional, raw view only). Defaults to 1."
                },
                "end_line": {
                    "type": "integer",
                    "description": "Last line to read, 1-indexed inclusive (optional, raw view only). Defaults to end of file."
                },
                "view": {
                    "type": "string",
                    "enum": ["raw", "map", "focus", "delta", "hybrid"],
                    "description": "Representation mode: raw (default), map (structural summary), focus (lines near query), delta (changes since last seen), hybrid (map plus exact snippets)."
                },
                "query": {
                    "type": "string",
                    "description": "Search term for focus/hybrid view — symbol name, function name, or keyword to locate."
                }
            },
            "required": ["path"]
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().ok_or_else(|| anyhow::anyhow!("Missing path"))?;
        let path = validate_path(path_str, security)?;
        let content = fs::read_to_string(&path)?;
        let session_id = args.get("__omen_session_id").and_then(|v| v.as_str());

        let view_mode = parse_file_view_mode(&args);

        // map/focus/delta/hybrid views bypass the range params — they operate on full content
        if view_mode == FileViewMode::Map {
            let map = generate_file_map(path_str, &content);
            let mut tracker = self.tracker.lock();
            return finalize_file_view_result(&mut tracker, path_str, map, &content, session_id);
        }

        if view_mode == FileViewMode::Focus {
            let query = args["query"].as_str().unwrap_or("");
            if query.is_empty() {
                return Err(anyhow::anyhow!("focus view requires a non-empty `query` parameter"));
            }
            let focus = generate_file_focus(path_str, &content, query, 15);
            let mut tracker = self.tracker.lock();
            return finalize_file_view_result(&mut tracker, path_str, focus, &content, session_id);
        }

        if view_mode == FileViewMode::Hybrid {
            let query = args.get("query").and_then(|v| v.as_str());
            let hybrid = generate_file_hybrid(path_str, &content, query);
            let mut tracker = self.tracker.lock();
            return finalize_file_view_result(&mut tracker, path_str, hybrid, &content, session_id);
        }

        if view_mode == FileViewMode::Delta {
            let Some(session_id) = session_id else {
                if _config.context_assembly.raw_fallback_policy.eq_ignore_ascii_case("strict") {
                    return Err(anyhow::anyhow!(
                        "delta view requires a session-scoped basis; none was available"
                    ));
                }
                let mut tracker = self.tracker.lock();
                return finalize_file_view_result(
                    &mut tracker,
                    path_str,
                    content.clone(),
                    &content,
                    None,
                );
            };

            let basis = crate::app_core::prompt_assembly::last_seen_file_basis(session_id, path_str);
            let Some(basis) = basis else {
                if _config
                    .context_assembly
                    .raw_fallback_policy
                    .eq_ignore_ascii_case("strict")
                {
                    return Err(anyhow::anyhow!(
                        "delta view requires a previously seen basis for {}",
                        path_str
                    ));
                }
                let mut tracker = self.tracker.lock();
                return finalize_file_view_result(
                    &mut tracker,
                    path_str,
                    content.clone(),
                    &content,
                    Some(session_id),
                );
            };

            let delta = generate_file_delta(path_str, &content, &basis);
            let mut tracker = self.tracker.lock();
            return finalize_file_view_result(
                &mut tracker,
                path_str,
                delta,
                &content,
                Some(session_id),
            );
        }

        // raw view — honour start_line / end_line
        let start_param = args["start_line"].as_u64();
        let end_param   = args["end_line"].as_u64();

        let display_content = if start_param.is_none() && end_param.is_none() {
            content.as_str()
        } else {
            let lines: Vec<&str> = content.lines().collect();
            let total = lines.len();
            if total == 0 {
                return Ok(format!("File: {}\n(empty file)\n", path_str));
            }
            let start_1 = start_param.unwrap_or(1).max(1) as usize;
            let end_1   = end_param.unwrap_or(total as u64) as usize;
            if start_1 > total {
                return Err(anyhow::anyhow!("start_line {} exceeds file length {} in {}", start_1, total, path_str));
            }
            if start_1 > end_1 {
                return Err(anyhow::anyhow!("start_line {} > end_line {} in {}", start_1, end_1, path_str));
            }
            let end_clamped = end_1.min(total);
            let slice = lines[(start_1 - 1)..end_clamped].join("\n");
            let formatted = format!("File: {}\nLines {}-{} of {}\n\n{}", path_str, start_1, end_clamped, total, slice);
            let mut tracker = self.tracker.lock();
            return finalize_file_view_result(
                &mut tracker,
                path_str,
                formatted,
                &content,
                session_id,
            );
        };

        let mut tracker = self.tracker.lock();
        finalize_file_view_result(
            &mut tracker,
            path_str,
            display_content.to_string(),
            &content,
            session_id,
        )
    }
}
