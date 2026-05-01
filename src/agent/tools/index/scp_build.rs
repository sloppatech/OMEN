pub struct ScpBuildTool;

#[async_trait]
impl Tool for ScpBuildTool {
    fn name(&self) -> &str { "scp_build" }

    fn description(&self) -> &str {
        "Build and persist a Structured Context Package (SCP): a deterministic, hash-addressed bundle of code context for replayable decisions. Supports code | ast_nit | hybrid representations (Rust files only for ast_nit). Writes one JSON file per SCP under the output directory."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "files": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "File paths to include (relative to cwd unless absolute)."
                },
                "file_ranges": {
                    "type": "object",
                    "description": "Optional per-file line ranges (1-based inclusive). Keys are file paths (either matching 'files' inputs or cwd-relative). Values are arrays of [start,end]. If provided, scp_build will slice code to these ranges (plus context lines).",
                    "additionalProperties": {
                        "type": "array",
                        "items": {
                            "type": "array",
                            "items": { "type": "integer" },
                            "minItems": 2,
                            "maxItems": 2
                        }
                    }
                },
                "representation": {
                    "type": "string",
                    "description": "code | ast_nit | hybrid. Defaults to code."
                },
                "output_dir": {
                    "type": "string",
                    "description": "Directory to write SCP JSON files into. Defaults to './SCP'."
                },
                "max_file_chars": {
                    "type": "integer",
                    "description": "Max code chars captured per file (default 20000)."
                },
                "range_context_lines": {
                    "type": "integer",
                    "description": "When file_ranges is used, include ±N lines around each range. Defaults to 2."
                },
                "range_merge_gap_lines": {
                    "type": "integer",
                    "description": "When file_ranges is used, merge adjacent ranges whose gap is <= N lines. Defaults to 3."
                },
                "max_ranges_per_file": {
                    "type": "integer",
                    "description": "When file_ranges is used, cap ranges per file after normalization. Defaults to 12."
                },
                "ast_max_nodes": {
                    "type": "integer",
                    "description": "Max AST nodes before truncation when representation includes ast_nit. Defaults to 50000."
                },
                "ast_max_output_chars": {
                    "type": "integer",
                    "description": "Max AST output chars before truncation when representation includes ast_nit. Defaults to 200000."
                },
                "ast_max_leaf_text_len": {
                    "type": "integer",
                    "description": "Max captured identifier/literal length in AST(NIT). Defaults to 80."
                },
                "supplements": {
                    "type": "array",
                    "description": "Optional non-file context blocks to include in the SCP (repo map, semantic hits, etc.). These are included in the SCP hash deterministically.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "kind": { "type": "string", "description": "Block kind, e.g. 'repo_map_lite', 'memory_semantic', 'docs_semantic'." },
                            "title": { "type": "string", "description": "Short human label." },
                            "provider": { "type": "string", "description": "Provider identifier (for explainability)." },
                            "text": { "type": "string", "description": "Block content." }
                        },
                        "required": ["kind","title","provider","text"]
                    }
                }
            },
            "required": ["files"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        use std::collections::BTreeMap;

        let files: Vec<String> = args["files"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Missing required field: files"))?
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        if files.is_empty() {
            return Err(anyhow::anyhow!("files list is empty"));
        }
        let mut files = files;
        files.sort();

        let representation = parse_representation(&args);
        let output_dir_str = args["output_dir"].as_str().unwrap_or("./SCP");
        let max_file_chars = args["max_file_chars"].as_u64().unwrap_or(20_000) as usize;
        let range_context_lines = args["range_context_lines"].as_u64().unwrap_or(2).clamp(0, 50) as usize;
        let range_merge_gap_lines = args["range_merge_gap_lines"].as_u64().unwrap_or(3).clamp(0, 200) as usize;
        let max_ranges_per_file = args["max_ranges_per_file"].as_u64().unwrap_or(12).clamp(1, 200) as usize;
        let ast_max_nodes = args["ast_max_nodes"].as_u64().unwrap_or(50_000) as usize;
        let ast_max_output_chars = args["ast_max_output_chars"].as_u64().unwrap_or(200_000) as usize;
        let ast_max_leaf_text_len = args["ast_max_leaf_text_len"].as_u64().unwrap_or(80) as usize;

        let file_ranges = parse_file_ranges(args.get("file_ranges"));

        let output_dir = validate_path(output_dir_str, security)?;
        fs::create_dir_all(&output_dir)?;

        let cwd = std::env::current_dir()?;
        let mut items: Vec<serde_json::Value> = Vec::new();
        let mut supplements: Vec<serde_json::Value> = args["supplements"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        // Deterministic ordering for hashing/rendering.
        supplements.sort_by(|a, b| {
            let ak = a.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let bk = b.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let at = a.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let bt = b.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let ap = a.get("provider").and_then(|v| v.as_str()).unwrap_or("");
            let bp = b.get("provider").and_then(|v| v.as_str()).unwrap_or("");
            (ap, ak, at).cmp(&(bp, bk, bt))
        });
        let mut package_hasher = Sha256::new();
        let mut total_code_tokens_est: usize = 0;
        let mut total_ast_tokens_est: usize = 0;

        let rep_bytes: &[u8] = match representation {
            CodeRepresentation::Code => b"rep=code",
            CodeRepresentation::AstNit => b"rep=ast_nit",
            CodeRepresentation::Hybrid => b"rep=hybrid",
        };
        package_hasher.update(rep_bytes);
        package_hasher.update(b"\n");
        package_hasher.update(format!("max_file_chars={}", max_file_chars).as_bytes());
        package_hasher.update(b"\n");
        package_hasher.update(format!("range_context_lines={}", range_context_lines).as_bytes());
        package_hasher.update(b"\n");
        package_hasher.update(format!("range_merge_gap_lines={}", range_merge_gap_lines).as_bytes());
        package_hasher.update(b"\n");
        package_hasher.update(format!("max_ranges_per_file={}", max_ranges_per_file).as_bytes());
        package_hasher.update(b"\n");
        package_hasher.update(format!("ast_max_nodes={}", ast_max_nodes).as_bytes());
        package_hasher.update(b"\n");
        package_hasher.update(format!("ast_max_output_chars={}", ast_max_output_chars).as_bytes());
        package_hasher.update(b"\n");
        package_hasher.update(format!("ast_max_leaf_text_len={}", ast_max_leaf_text_len).as_bytes());
        package_hasher.update(b"\n");

        // Supplements are hashed before file items so the hash changes if high-level context changes.
        for s in &supplements {
            let kind = s.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let title = s.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let provider = s.get("provider").and_then(|v| v.as_str()).unwrap_or("");
            let text = s.get("text").and_then(|v| v.as_str()).unwrap_or("");
            package_hasher.update(b"supplement:");
            package_hasher.update(provider.as_bytes());
            package_hasher.update(b"|");
            package_hasher.update(kind.as_bytes());
            package_hasher.update(b"|");
            package_hasher.update(title.as_bytes());
            package_hasher.update(b"\n");
            package_hasher.update(text.as_bytes());
            package_hasher.update(b"\n");
        }

        for file in &files {
            let full = {
                let p = std::path::PathBuf::from(file);
                if p.is_absolute() { p } else { cwd.join(file) }
            };
            let validated = validate_path(&full.to_string_lossy(), security)?;
            let ext = validated.extension().and_then(|e| e.to_str()).unwrap_or("");

            let full_text = fs::read_to_string(&validated)?;
            let mut full_hasher = Sha256::new();
            full_hasher.update(full_text.as_bytes());
            let full_hash = format!("{:x}", full_hasher.finalize());

            let (mut code, included_ranges) = if let Some(r) = ranges_for_file(&file_ranges, file, &validated, &cwd) {
                let lines: Vec<&str> = full_text.lines().collect();
                let norm = normalize_ranges(r, lines.len(), range_context_lines, range_merge_gap_lines, max_ranges_per_file);
                let sliced = slice_lines_with_markers(&lines, &norm);
                (sliced, norm)
            } else {
                (full_text.clone(), Vec::<(usize, usize)>::new())
            };

            // Always apply max_file_chars as a hard cap.
            let truncated_code = code.len() > max_file_chars;
            if truncated_code {
                code.truncate(max_file_chars);
            }
            let code_tokens_est = estimate_tokens_heuristic(&code);
            total_code_tokens_est += code_tokens_est;

            let mut included_hasher = Sha256::new();
            included_hasher.update(code.as_bytes());
            let included_code_hash = format!("{:x}", included_hasher.finalize());

            let (ast_nit, ast_stats) = if ext == "rs" && representation != CodeRepresentation::Code {
                match crate::indexer::serialize_rust_ast_nit(
                    &full_text,
                    crate::indexer::AstNitOptions {
                        include_unnamed: false,
                        max_nodes: ast_max_nodes,
                        max_output_chars: ast_max_output_chars,
                        max_leaf_text_len: ast_max_leaf_text_len,
                    },
                ) {
                    Ok((s, stats)) => (Some(s), Some(stats)),
                    Err(_) => (None, None),
                }
            } else {
                (None, None)
            };
            let ast_tokens_est = ast_nit
                .as_deref()
                .map(estimate_tokens_heuristic)
                .unwrap_or(0);
            total_ast_tokens_est += ast_tokens_est;

            let rel_path = validated
                .strip_prefix(&cwd)
                .unwrap_or(&validated)
                .to_string_lossy()
                .to_string();

            // Hash the normalized ranges explicitly (even though they affect `code`) so different
            // slicing strategies can't accidentally collide.
            package_hasher.update(b"ranges:");
            if included_ranges.is_empty() {
                package_hasher.update(b"none\n");
            } else {
                for (s, e) in &included_ranges {
                    package_hasher.update(format!("{}-{},", s, e).as_bytes());
                }
                package_hasher.update(b"\n");
            }
            package_hasher.update(rel_path.as_bytes());
            package_hasher.update(b"\n");
            package_hasher.update(included_code_hash.as_bytes());
            package_hasher.update(b"\n");
            if let Some(ref ast) = ast_nit {
                let mut h = Sha256::new();
                h.update(ast.as_bytes());
                let ast_hash = format!("{:x}", h.finalize());
                package_hasher.update(ast_hash.as_bytes());
                package_hasher.update(b"\n");
            }

            let mut meta = BTreeMap::<String, serde_json::Value>::new();
            meta.insert("path".to_string(), serde_json::Value::String(rel_path));
            meta.insert("path_input".to_string(), serde_json::Value::String(file.clone()));
            meta.insert("ext".to_string(), serde_json::Value::String(ext.to_string()));
            meta.insert("full_hash".to_string(), serde_json::Value::String(full_hash));
            meta.insert("included_code_hash".to_string(), serde_json::Value::String(included_code_hash));
            meta.insert("code_truncated".to_string(), serde_json::Value::Bool(truncated_code));
            meta.insert(
                "code_sliced".to_string(),
                serde_json::Value::Bool(!included_ranges.is_empty()),
            );
            if !included_ranges.is_empty() {
                meta.insert(
                    "included_ranges".to_string(),
                    serde_json::Value::Array(
                        included_ranges
                            .iter()
                            .map(|(s, e)| serde_json::json!([*s as u64, *e as u64]))
                            .collect(),
                    ),
                );
            }
            meta.insert("code_tokens_est".to_string(), serde_json::Value::Number((code_tokens_est as u64).into()));
            if ast_tokens_est > 0 {
                meta.insert("ast_tokens_est".to_string(), serde_json::Value::Number((ast_tokens_est as u64).into()));
            }

            let mut body = BTreeMap::<String, serde_json::Value>::new();
            if representation != CodeRepresentation::AstNit || ext != "rs" {
                body.insert("code".to_string(), serde_json::Value::String(code));
            }
            if let Some(ast) = ast_nit {
                body.insert("ast_nit".to_string(), serde_json::Value::String(ast));
            }
            if let Some(stats) = ast_stats {
                body.insert(
                    "ast_stats".to_string(),
                    serde_json::json!({
                        "nodes_emitted": stats.nodes_emitted,
                        "truncated_by_nodes": stats.truncated_by_nodes,
                        "truncated_by_chars": stats.truncated_by_chars
                    }),
                );
            }

            items.push(serde_json::json!({
                "meta": meta,
                "body": body,
            }));
        }

        let hash = format!("{:x}", package_hasher.finalize());
        let out_path = output_dir.join(format!("{}.json", hash));

        let package = serde_json::json!({
            "version": 1,
            "generated_at": chrono::Utc::now().to_rfc3339(),
            "generator": {
                "tool": "scp_build",
                "omen_version": env!("CARGO_PKG_VERSION"),
            },
            "hash": hash,
            "representation": match representation {
                CodeRepresentation::Code => "code",
                CodeRepresentation::AstNit => "ast_nit",
                CodeRepresentation::Hybrid => "hybrid",
            },
            "options": {
                "max_file_chars": max_file_chars,
                "ast_max_nodes": ast_max_nodes,
                "ast_max_output_chars": ast_max_output_chars,
                "ast_max_leaf_text_len": ast_max_leaf_text_len
            },
            "stats": {
                "total_items": files.len(),
                "supplement_blocks": supplements.len(),
                "total_code_tokens_est": total_code_tokens_est,
                "total_ast_tokens_est": total_ast_tokens_est,
                "total_tokens_est": total_code_tokens_est + total_ast_tokens_est
            },
            "supplements": supplements,
            "items": items
        });

        fs::write(&out_path, serde_json::to_string_pretty(&package)?)?;

        Ok(format!(
            "SCP built: {}\nSaved to: {}\nItems: {}",
            package["hash"].as_str().unwrap_or_default(),
            out_path.display(),
            files.len()
        ))
    }
}

fn estimate_tokens_heuristic(text: &str) -> usize {
    // Keep this deterministic, fast, and similar to Session's heuristic.
    (text.chars().count() / 4).max(1)
}

fn parse_file_ranges(
    v: Option<&serde_json::Value>,
) -> std::collections::BTreeMap<String, Vec<(usize, usize)>> {
    use std::collections::BTreeMap;
    let mut out: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    let Some(obj) = v.and_then(|x| x.as_object()) else {
        return out;
    };

    for (k, v) in obj {
        let Some(ranges) = v.as_array() else { continue };
        let mut parsed: Vec<(usize, usize)> = Vec::new();
        for r in ranges {
            let Some(pair) = r.as_array() else { continue };
            if pair.len() != 2 {
                continue;
            }
            let Some(a) = pair[0].as_u64() else { continue };
            let Some(b) = pair[1].as_u64() else { continue };
            let (mut s, mut e) = (a as usize, b as usize);
            if s == 0 || e == 0 {
                continue;
            }
            if s > e {
                std::mem::swap(&mut s, &mut e);
            }
            parsed.push((s, e));
        }
        if !parsed.is_empty() {
            out.insert(k.clone(), parsed);
        }
    }

    out
}

fn ranges_for_file<'a>(
    ranges: &'a std::collections::BTreeMap<String, Vec<(usize, usize)>>,
    file_input: &str,
    validated_abs: &std::path::Path,
    cwd: &std::path::Path,
) -> Option<&'a [(usize, usize)]> {
    if let Some(r) = ranges.get(file_input) {
        return Some(r.as_slice());
    }

    let abs_key = validated_abs.to_string_lossy().to_string();
    if let Some(r) = ranges.get(&abs_key) {
        return Some(r.as_slice());
    }

    let rel_key = validated_abs
        .strip_prefix(cwd)
        .unwrap_or(validated_abs)
        .to_string_lossy()
        .to_string();
    ranges.get(&rel_key).map(|r| r.as_slice())
}

fn normalize_ranges(
    ranges: &[(usize, usize)],
    total_lines: usize,
    context_lines: usize,
    merge_gap_lines: usize,
    max_ranges: usize,
) -> Vec<(usize, usize)> {
    if total_lines == 0 || ranges.is_empty() {
        return Vec::new();
    }

    let mut norm: Vec<(usize, usize)> = Vec::new();
    for (s, e) in ranges {
        let mut start = (*s).max(1);
        let mut end = (*e).max(1);
        if start > end {
            std::mem::swap(&mut start, &mut end);
        }

        start = start.saturating_sub(context_lines);
        if start == 0 {
            start = 1;
        }
        end = end.saturating_add(context_lines);
        if end > total_lines {
            end = total_lines;
        }
        if start > total_lines {
            start = total_lines;
        }
        if start > end {
            continue;
        }
        norm.push((start, end));
    }

    norm.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (s, e) in norm {
        if let Some(last) = merged.last_mut() {
            let gap_merge_threshold = last.1.saturating_add(merge_gap_lines + 1);
            if s <= gap_merge_threshold {
                if e > last.1 {
                    last.1 = e;
                }
                continue;
            }
        }
        merged.push((s, e));
    }

    if merged.len() > max_ranges {
        merged.truncate(max_ranges);
    }
    merged
}

fn slice_lines_with_markers(lines: &[&str], ranges: &[(usize, usize)]) -> String {
    if ranges.is_empty() {
        return lines.join("\n");
    }

    let mut out = String::new();
    let mut prev_end: Option<usize> = None;

    for (idx, (start, end)) in ranges.iter().enumerate() {
        let s0 = start.saturating_sub(1);
        let e0 = (*end).min(lines.len());
        if e0 == 0 || s0 >= e0 {
            continue;
        }

        if let Some(p_end) = prev_end {
            if s0 > p_end {
                let omitted_from = p_end + 1;
                let omitted_to = s0;
                let omitted_count = omitted_to.saturating_sub(omitted_from) + 1;
                out.push_str(&format!(
                    "\n…(omitted {} line(s): {}..{})…\n",
                    omitted_count, omitted_from, omitted_to
                ));
            } else if idx > 0 {
                out.push('\n');
            }
        }

        for (i, line) in lines[s0..e0].iter().enumerate() {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            let line_no = s0 + i + 1;
            out.push_str(&format!("{:>6} | {}", line_no, line));
        }

        prev_end = Some(e0);
    }

    out
}
