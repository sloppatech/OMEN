pub struct DocumentCodebaseTool {
    pub event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SeeAlsoMode {
    None,
    Auto,
    Curated,
    Both,
}

fn parse_see_also_mode(args: &serde_json::Value) -> SeeAlsoMode {
    match args
        .get("see_also")
        .and_then(|v| v.as_str())
        .unwrap_or("both")
        .to_ascii_lowercase()
        .as_str()
    {
        "none" => SeeAlsoMode::None,
        "auto" => SeeAlsoMode::Auto,
        "curated" => SeeAlsoMode::Curated,
        _ => SeeAlsoMode::Both,
    }
}

#[derive(Debug, Clone, serde::Deserialize, Default)]
struct DocCuration {
    #[serde(default)]
    symbols: Vec<CuratedSymbol>,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct CuratedSymbol {
    file: String,
    name: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    line: Option<usize>,
    #[serde(default)]
    mode: Option<String>, // replace|append
    #[serde(default)]
    see_also: Vec<CuratedRef>,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct CuratedRef {
    file: String,
    name: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    line: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SymbolKey {
    file: String, // root-relative path string
    name: String,
    line: usize,
    kind: String,
}

#[derive(Debug, Clone)]
struct SeeAlsoTarget {
    key: SymbolKey,
    doc_path: std::path::PathBuf, // absolute path
}

fn rust_identifiers_in_snippet(snippet: &str) -> std::collections::HashSet<String> {
    use tree_sitter::{Parser, Query, QueryCursor};
    let mut parser = Parser::new();
    if parser.set_language(&tree_sitter_rust::language()).is_err() {
        return std::collections::HashSet::new();
    }
    let Some(tree) = parser.parse(snippet, None) else {
        return std::collections::HashSet::new();
    };
    let query_str = r#"
        (identifier) @id
        (type_identifier) @id
        (field_identifier) @id
    "#;
    let query = match Query::new(&tree_sitter_rust::language(), query_str) {
        Ok(q) => q,
        Err(_) => return std::collections::HashSet::new(),
    };
    let mut cursor = QueryCursor::new();
    let mut out = std::collections::HashSet::new();
    for m in cursor.matches(&query, tree.root_node(), snippet.as_bytes()) {
        for cap in m.captures {
            if let Ok(text) = cap.node.utf8_text(snippet.as_bytes()) {
                let t = text.trim();
                if !t.is_empty() {
                    out.insert(t.to_string());
                }
            }
        }
    }
    out
}

fn auto_see_also(
    current: &SymbolKey,
    file_tags: &[crate::indexer::Tag],
    doc_root: &std::path::Path,
    root: &std::path::Path,
    file_path: &std::path::Path,
    snippet: &str,
    max: usize,
) -> Vec<SeeAlsoTarget> {
    let idents = if current.file.ends_with(".rs") {
        rust_identifiers_in_snippet(snippet)
    } else {
        std::collections::HashSet::new()
    };

    let sym_dir = sym_dir_for_file(doc_root, root, file_path);
    let stable_names = stable_symbol_names_for_file(file_tags);
    let mut candidates: Vec<(bool, usize, String, SeeAlsoTarget)> = Vec::new();

    for t in file_tags.iter() {
        if t.name == current.name && t.line == current.line {
            continue;
        }
        if !matches!(t.kind.as_str(), "fn" | "struct" | "enum" | "trait") {
            continue;
        }
        let referenced = idents.contains(&t.name);
        let key = SymbolKey {
            file: current.file.clone(),
            name: t.name.clone(),
            line: t.line,
            kind: t.kind.clone(),
        };
        let stable_name = stable_name_for_tag(&stable_names, t);
        let doc_path = sym_dir.join(format!("{}.md", state_key_for_symbol(&stable_name, t.line)));
        candidates.push((
            referenced,
            t.line,
            t.name.clone(),
            SeeAlsoTarget { key, doc_path },
        ));
    }

    candidates.sort_by(|a, b| {
        // referenced first, then by line, then name
        b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.2.cmp(&b.2))
    });

    candidates
        .into_iter()
        .take(max)
        .map(|(_, _, _, t)| t)
        .collect()
}

fn select_curated_symbol<'a>(cur: &'a DocCuration, current: &SymbolKey) -> Option<&'a CuratedSymbol> {
    let mut matches: Vec<&CuratedSymbol> = cur
        .symbols
        .iter()
        .filter(|s| s.file == current.file && s.name == current.name)
        .collect();

    let by_line: Vec<&CuratedSymbol> = matches
        .iter()
        .copied()
        .filter(|s| s.line == Some(current.line))
        .collect();
    if by_line.len() == 1 {
        return Some(by_line[0]);
    }
    if !by_line.is_empty() {
        matches = by_line;
    }

    let by_kind: Vec<&CuratedSymbol> = matches
        .iter()
        .copied()
        .filter(|s| s.kind.as_deref() == Some(current.kind.as_str()))
        .collect();
    if by_kind.len() == 1 {
        return Some(by_kind[0]);
    }

    if matches.len() == 1 {
        return Some(matches[0]);
    }

    None
}

fn resolve_curated_targets(
    curated: &CuratedSymbol,
    symbol_index: &std::collections::BTreeMap<(String, String, usize), SeeAlsoTarget>,
) -> Result<Vec<SeeAlsoTarget>> {
    let mut out = Vec::new();
    for r in curated.see_also.iter() {
        if let Some(line) = r.line {
            let Some(t) = symbol_index.get(&(r.file.clone(), r.name.clone(), line)) else {
                return Err(anyhow::anyhow!(
                    "Curated see_also target not found: {}::{}@{}",
                    r.file,
                    r.name,
                    line
                ));
            };
            out.push(t.clone());
            continue;
        }

        let mut matches: Vec<SeeAlsoTarget> = symbol_index
            .iter()
            .filter(|((file, name, _line), _)| file == &r.file && name == &r.name)
            .map(|(_, t)| t.clone())
            .collect();

        if let Some(kind) = r.kind.as_deref() {
            matches.retain(|t| t.key.kind == kind);
        }

        if matches.len() == 1 {
            out.push(matches.remove(0));
        } else if matches.is_empty() {
            return Err(anyhow::anyhow!("Curated see_also target not found: {}::{}", r.file, r.name));
        } else {
            return Err(anyhow::anyhow!(
                "Curated see_also target is ambiguous: {}::{}",
                r.file,
                r.name
            ));
        }
    }
    Ok(out)
}


#[async_trait]
impl Tool for DocumentCodebaseTool {
    fn name(&self) -> &str { "document_codebase" }
    fn description(&self) -> &str {
        "Walk a directory deterministically and document each fn/struct/enum/trait symbol with the LLM using a Delphi 5-style Markdown schema. One .md file is written per symbol under DOCUMENTATION/{rel_path}/{stem}/. A per-source-file {stem}.state.json tracks progress so interrupted runs can be resumed. Optional `_module_summary.md` and `_crate_summary.md` synthesis can be generated downstream from the symbol docs. Progress is reported in real-time."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Root directory to document. Defaults to '.'."
                },
                "representation": {
                    "type": "string",
                    "description": "Representation to provide to the LLM for Rust files: code | ast_nit | hybrid. Defaults to code."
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
                "see_also": {
                    "type": "string",
                    "description": "Delphi-style crosslinks: none | auto | curated | both. Defaults to both."
                },
                "see_also_max": {
                    "type": "integer",
                    "description": "Maximum number of See also links (default 8)."
                },
                "curation_path": {
                    "type": "string",
                    "description": "Optional YAML file for curated See also links. Defaults to '{doc_root}/.curation.yaml'."
                },
                "curation_mode": {
                    "type": "string",
                    "description": "Default curated merge mode if not specified per symbol: replace | append. Defaults to replace."
                },
                "refresh_links": {
                    "type": "boolean",
                    "description": "If true, refresh/overwrite See also blocks for already-documented symbols without invoking the LLM. Defaults to false."
                },
                "doc_root": {
                    "type": "string",
                    "description": "Output root for documentation files. Defaults to './DOCUMENTATION'."
                },
                "extensions": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "File extensions to include (without dot). Defaults to [\"rs\", \"c\", \"h\", \"ino\"]."
                },
                "force": {
                    "type": "boolean",
                    "description": "Ignore saved state and restart from scratch. Defaults to false."
                },
                "max_parallel": {
                    "type": "integer",
                    "description": "Maximum concurrent LLM calls. Defaults to 3."
                },
                "module_summaries": {
                    "type": "boolean",
                    "description": "Generate `_module_summary.md` for each documented directory from the generated symbol docs. Defaults to false."
                },
                "module_summaries_recursive": {
                    "type": "boolean",
                    "description": "Also generate `DOCUMENTATION/_crate_summary.md` from module summaries. Requires `module_summaries=true`. Defaults to false."
                },
                "module_summary_force": {
                    "type": "boolean",
                    "description": "Ignore module summary state cache and regenerate summaries. Does not affect per-symbol docs. Defaults to false."
                }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        use std::collections::BTreeSet;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::sync::Semaphore;

        let path_str     = args["path"].as_str().unwrap_or(".");
        let representation = parse_representation(&args);
        let ast_max_nodes = args["ast_max_nodes"].as_u64().unwrap_or(50_000) as usize;
        let ast_max_output_chars = args["ast_max_output_chars"].as_u64().unwrap_or(200_000) as usize;
        let ast_max_leaf_text_len = args["ast_max_leaf_text_len"].as_u64().unwrap_or(80) as usize;
        let see_also_mode = parse_see_also_mode(&args);
        let see_also_max = args["see_also_max"].as_u64().unwrap_or(8).clamp(0, 50) as usize;
        let curation_mode_default = args["curation_mode"].as_str().unwrap_or("replace").to_ascii_lowercase();
        let refresh_links = args["refresh_links"].as_bool().unwrap_or(false);
        let doc_root_str = args["doc_root"].as_str().unwrap_or("./DOCUMENTATION");
        let curation_path_override = args["curation_path"].as_str().map(|s| s.to_string());
        let extensions: Vec<String> = args["extensions"].as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_else(|| vec!["rs".to_string(), "c".to_string(), "h".to_string(), "ino".to_string()]);
        let force = args["force"].as_bool().unwrap_or(false);
        let max_parallel = args["max_parallel"].as_u64().unwrap_or(3) as usize;
        let module_summaries = args["module_summaries"].as_bool().unwrap_or(false);
        let module_summaries_recursive = args["module_summaries_recursive"].as_bool().unwrap_or(false);
        let module_summary_force = args["module_summary_force"].as_bool().unwrap_or(false);

        if module_summaries_recursive && !module_summaries {
            return Err(anyhow::anyhow!(
                "module_summaries_recursive requires module_summaries=true"
            ));
        }

        let root     = validate_path(path_str, security)?;
        let doc_root = std::path::PathBuf::from(doc_root_str);

        let curation_path = curation_path_override
            .unwrap_or_else(|| doc_root.join(".curation.yaml").to_string_lossy().to_string());
        let curation_path = validate_path(&curation_path, security).ok();

        let curation: DocCuration = if matches!(see_also_mode, SeeAlsoMode::Curated | SeeAlsoMode::Both) {
            if let Some(p) = curation_path.as_ref() {
                if p.exists() {
                    let text = fs::read_to_string(p).unwrap_or_default();
                    serde_yaml::from_str::<DocCuration>(&text).unwrap_or_default()
                } else {
                    DocCuration::default()
                }
            } else {
                DocCuration::default()
            }
        } else {
            DocCuration::default()
        };

        let worker_cfg = worker_llm_config(config);
        let worker_client = crate::llm::openai_compat::OpenAiCompatClient::new(worker_cfg.clone());
        let is_worker_remote = worker_cfg.host != config.llm.host || worker_cfg.port != config.llm.port;
        let primary_client = if is_worker_remote {
            Some(crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone()))
        } else {
            None
        };

        let walker = ignore::WalkBuilder::new(&root).standard_filters(true).build();
        let mut files: Vec<PathBuf> = Vec::new();
        for entry in walker {
            let entry = match entry { Ok(e) => e, Err(_) => continue };
            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) { continue; }
            let p = entry.path().to_path_buf();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_string();
            if extensions.contains(&ext) { files.push(p); }
        }
        files.sort();

        if files.is_empty() {
            return Ok(format!("No files found matching extensions {:?} under {}", extensions, root.display()));
        }

        // Count total symbols across all files
        let mut total_symbols = 0usize;
        let mut file_symbols: Vec<(PathBuf, Vec<crate::indexer::Tag>)> = Vec::new();
        for file_path in &files {
            let content = match fs::read_to_string(file_path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let tags: Vec<crate::indexer::Tag> = crate::indexer::extract_tags(file_path, &content)
                .unwrap_or_default()
                .into_iter()
                .filter(|t| matches!(t.kind.as_str(), "fn" | "struct" | "enum" | "trait"))
                .collect();
            if tags.is_empty() { continue; }
            total_symbols += tags.len();
            file_symbols.push((file_path.clone(), tags));
        }

        if total_symbols == 0 {
            return Ok(format!("No documentable symbols (fn/struct/enum/trait) found in {} files.", files.len()));
        }

        // Build a global symbol index for curated cross-file "See also" links.
        let mut symbol_index: std::collections::BTreeMap<(String, String, usize), SeeAlsoTarget> = std::collections::BTreeMap::new();
        for (file_path, tags) in &file_symbols {
            let rel_file = normalize_rel_path(&root, file_path);
            let sym_dir = sym_dir_for_file(&doc_root, &root, file_path);
            let stable_names = stable_symbol_names_for_file(tags);
            for t in tags.iter() {
                let key = SymbolKey {
                    file: rel_file.clone(),
                    name: t.name.clone(),
                    line: t.line,
                    kind: t.kind.clone(),
                };
                let stable_name = stable_name_for_tag(&stable_names, t);
                let doc_path = sym_dir.join(format!("{}.md", state_key_for_symbol(&stable_name, t.line)));
                symbol_index.insert(
                    (key.file.clone(), key.name.clone(), key.line),
                    SeeAlsoTarget { key, doc_path },
                );
            }
        }
        let symbol_index = Arc::new(symbol_index);
        let curation = Arc::new(curation);

        // Start event is emitted after pre-computation so already_skipped is accurate.
        // (emitted below, after skip_count.store)

        let overall_start = std::time::Instant::now();
        let done_count = Arc::new(AtomicUsize::new(0));
        let error_count = Arc::new(AtomicUsize::new(0));
        let skip_count = Arc::new(AtomicUsize::new(0));

        // Pre-compute pending work per file before spawning any tasks.
        // This avoids acquiring semaphore slots for already-complete files and
        // eliminates redundant state/content reads inside tasks on resume.
        struct FileWork {
            file_path: PathBuf,
            content: Arc<String>,
            relative: PathBuf,
            ext: String,
            sym_dir: PathBuf,
            state_path: PathBuf,
            completed: BTreeSet<String>,
            pending: Vec<crate::indexer::Tag>,
            all_tags: Vec<crate::indexer::Tag>,
            stable_names: std::collections::BTreeMap<(String, usize), String>,
        }

        let mut file_work: Vec<FileWork> = Vec::new();
        let mut initial_skip = 0usize;
        let mut broken_docs: Vec<String> = Vec::new();

        for (file_path, tags) in &file_symbols {
            let content = match fs::read_to_string(file_path) {
                Ok(c) => c,
                Err(_) => {
                    initial_skip += tags.len();
                    continue;
                }
            };

            let sym_dir = sym_dir_for_file(&doc_root, &root, file_path);
            let stable_names = stable_symbol_names_for_file(tags);
            let source_stem = file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();
            let state_path = sym_dir.join(format!("{}.state.json", source_stem));

            let completed: BTreeSet<String> = if !force && state_path.exists() {
                let text = fs::read_to_string(&state_path).unwrap_or_default();
                let val: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
                val["completed"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default()
            } else {
                BTreeSet::new()
            };

            // Integrity cleanup:
            // - remove completed entries whose .md is missing (broken)
            // - remove completed entries that no longer correspond to a symbol in this file (orphan)
            let rel_display = normalize_rel_path(&root, file_path);
            let expected_keys: BTreeSet<String> = tags
                .iter()
                .map(|t| {
                    let stable_name = stable_name_for_tag(&stable_names, t);
                    state_key_for_symbol(&stable_name, t.line)
                })
                .collect();

            let mut completed = completed;
            let mut cleaned = false;
            let snapshot: Vec<String> = completed.iter().cloned().collect();
            for key in snapshot {
                let md = sym_dir.join(format!("{}.md", key));
                if !md.exists() {
                    broken_docs.push(format!("{}::{}", rel_display, key));
                    completed.remove(&key);
                    cleaned = true;
                    continue;
                }
                if !expected_keys.contains(&key) {
                    let _ = fs::remove_file(&md);
                    completed.remove(&key);
                    cleaned = true;
                }
            }
            if cleaned && !force {
                fs::create_dir_all(&sym_dir).ok();
                let state = serde_json::json!({ "completed": completed.iter().collect::<Vec<_>>() });
                if let Ok(json) = serde_json::to_string_pretty(&state) {
                    fs::write(&state_path, json).ok();
                }
            }

            let pending: Vec<_> = tags
                .iter()
                .filter(|t| {
                    let stable_name = stable_name_for_tag(&stable_names, t);
                    !completed.contains(&state_key_for_symbol(&stable_name, t.line))
                })
                .cloned()
                .collect();

            initial_skip += tags.len() - pending.len();

            let needs_work = !pending.is_empty()
                || (refresh_links && !matches!(see_also_mode, SeeAlsoMode::None));
            if !needs_work {
                continue;
            }

            let relative = file_path
                .strip_prefix(&root)
                .unwrap_or(file_path)
                .to_path_buf();
            let ext = file_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_string();

            file_work.push(FileWork {
                file_path: file_path.clone(),
                content: Arc::new(content),
                relative,
                ext,
                sym_dir,
                state_path,
                completed,
                pending,
                all_tags: tags.clone(),
                stable_names,
            });
        }

        skip_count.store(initial_skip, Ordering::SeqCst);

        // Publish start event now that initial_skip is known, so the UI can
        // display the correct already-completed count from the first render.
        if let Some(ref bus) = self.event_bus {
            let _ = bus.publish(crate::app_core::events::AppEvent::System(
                crate::app_core::events::SystemEvent::DocumentationStarted {
                    total_files: file_symbols.len(),
                    total_symbols,
                    already_skipped: initial_skip,
                }
            ));
        }

        let semaphore = Arc::new(Semaphore::new(max_parallel));
        let file_symbols_count = file_symbols.len();
        let mut join_handles = Vec::new();

        for work in file_work {
            let doc_root = doc_root.clone();
            let root = root.clone();
            let representation = representation;
            let ast_max_nodes = ast_max_nodes;
            let ast_max_output_chars = ast_max_output_chars;
            let ast_max_leaf_text_len = ast_max_leaf_text_len;
            let see_also_mode = see_also_mode;
            let see_also_max = see_also_max;
            let curation_mode_default = curation_mode_default.clone();
            let symbol_index = symbol_index.clone();
            let curation = curation.clone();
            let refresh_links = refresh_links;
            let done_count = done_count.clone();
            let error_count = error_count.clone();
            let total_symbols = total_symbols;
            let sem = semaphore.clone();
            let bus = self.event_bus.clone();
            let worker_client = worker_client.clone();
            let primary_client = primary_client.clone();
            let is_worker_remote = is_worker_remote;
            let initial_skip = initial_skip;

            let handle = tokio::spawn(async move {
                let _permit = sem.acquire().await.unwrap();
                let file_start = std::time::Instant::now();

                let FileWork {
                    file_path,
                    content,
                    relative,
                    ext,
                    sym_dir,
                    state_path,
                    mut completed,
                    pending,
                    all_tags,
                    stable_names,
                } = work;

                if pending.is_empty() {
                    // refresh_links pass only — no LLM calls needed.
                    if refresh_links && !matches!(see_also_mode, SeeAlsoMode::None) {
                        for tag in &all_tags {
                            let stable_name = stable_name_for_tag(&stable_names, tag);
                            let state_key = state_key_for_symbol(&stable_name, tag.line);
                            if !completed.contains(&state_key) {
                                continue;
                            }
                            let out_path = sym_dir.join(format!("{}.md", state_key));
                            if !out_path.exists() {
                                continue;
                            }

                            let lines: Vec<&str> = content.lines().collect();
                            let start = (tag.line.saturating_sub(1)).min(lines.len());
                            let end = tag.end_line.min(lines.len());
                            let snippet = lines.get(start..end).unwrap_or(&[]).join("\n");

                            let rel_file = normalize_rel_path(&root, &file_path);
                            let current = SymbolKey {
                                file: rel_file.clone(),
                                name: tag.name.clone(),
                                line: tag.line,
                                kind: tag.kind.clone(),
                            };

                            let mut targets: Vec<SeeAlsoTarget> = Vec::new();
                            match see_also_mode {
                                SeeAlsoMode::Auto => {
                                    targets.extend(auto_see_also(
                                        &current, &all_tags, &doc_root, &root, &file_path, &snippet, see_also_max,
                                    ));
                                }
                                SeeAlsoMode::Curated | SeeAlsoMode::Both => {
                                    if matches!(see_also_mode, SeeAlsoMode::Both) {
                                        targets.extend(auto_see_also(
                                            &current, &all_tags, &doc_root, &root, &file_path, &snippet, see_also_max,
                                        ));
                                    }
                                    if let Some(cur_entry) = select_curated_symbol(&curation, &current) {
                                        if let Ok(mut curated_targets) = resolve_curated_targets(cur_entry, &symbol_index) {
                                            let mode = cur_entry
                                                .mode
                                                .as_deref()
                                                .unwrap_or(curation_mode_default.as_str())
                                                .to_ascii_lowercase();
                                            if mode == "replace" {
                                                targets = curated_targets;
                                            } else {
                                                targets.append(&mut curated_targets);
                                            }
                                        }
                                    } else if matches!(see_also_mode, SeeAlsoMode::Curated) {
                                        targets.clear();
                                    }
                                }
                                SeeAlsoMode::None => {}
                            }

                            let mut seen: std::collections::HashSet<(String, String, usize)> = std::collections::HashSet::new();
                            targets.retain(|t| seen.insert((t.key.file.clone(), t.key.name.clone(), t.key.line)));
                            if targets.len() > see_also_max {
                                targets.truncate(see_also_max);
                            }

                            let block = if targets.is_empty() {
                                None
                            } else {
                                let mut owned: Vec<(String, std::path::PathBuf)> = Vec::new();
                                for t in targets.iter() {
                                    let from_dir = out_path.parent().unwrap_or(&sym_dir);
                                    let link = relative_path(from_dir, &t.doc_path);
                                    owned.push((t.key.name.clone(), link));
                                }
                                let refs: Vec<(&str, &std::path::Path)> = owned
                                    .iter()
                                    .map(|(l, p)| (l.as_str(), p.as_path()))
                                    .collect();
                                Some(build_see_also_block(&refs, see_also_max))
                            };

                            if let Ok(existing) = fs::read_to_string(&out_path) {
                                let updated = upsert_see_also_block(&existing, block.as_deref());
                                let _ = fs::write(&out_path, updated);
                            }
                        }
                    }
                    return;
                }

                fs::create_dir_all(&sym_dir).ok();

                for tag in &pending {
                    let stable_name = stable_name_for_tag(&stable_names, tag);
                    let state_key = state_key_for_symbol(&stable_name, tag.line);
                    let lines: Vec<&str> = content.lines().collect();
                    let start = (tag.line.saturating_sub(1)).min(lines.len());
                    let end = tag.end_line.min(lines.len());
                    let snippet = lines[start..end].join("\n");
                    let snippet_ast_nit = if ext == "rs" && representation != CodeRepresentation::Code {
                        crate::indexer::serialize_rust_ast_nit(
                            &snippet,
                            crate::indexer::AstNitOptions {
                                include_unnamed: false,
                                max_nodes: ast_max_nodes,
                                max_output_chars: ast_max_output_chars,
                                max_leaf_text_len: ast_max_leaf_text_len,
                            },
                        )
                        .ok()
                    } else {
                        None
                    };

                    let sys_msg = format!(
                        "You are a technical documentation writer generating Delphi 5-style helpfile topics in Markdown.\n\
                         Produce EXACTLY this structure (omit sections that do not apply):\n\n\
                         ## {name}\n\n\
                         **Syntax:**\n\
                         ```{lang}\n\
                         {{signature or full declaration}}\n\
                         ```\n\n\
                         **Description:**\n\
                         One or two concise sentences describing what this symbol does or represents.\n\n\
                         **Parameters:**\n\
                         - `param` — description\n\n\
                         **Returns:**\n\
                         Description of the return value (functions only).\n\n\
                         **Example:**\n\
                         ```{lang}\n\
                         // minimal usage example\n\
                         ```\n\n\
                         Topics must be focused, short, and self-contained. Do not repeat obvious information.",
                        name = tag.name,
                        lang = ext
                    );

                    let user_msg = build_document_user_msg(
                        representation,
                        &tag.kind,
                        &tag.name,
                        &relative.display().to_string(),
                        tag.line,
                        tag.end_line,
                        &ext,
                        &snippet,
                        snippet_ast_nit.map(|(s, stats)| (s, stats)),
                    );

                    let messages = vec![
                        crate::llm::Message {
                            role: "system".to_string(),
                            content: sys_msg,
                            name: None, tool_calls: None, tool_call_id: None,
                        },
                        crate::llm::Message {
                            role: "user".to_string(),
                            content: user_msg,
                            name: None, tool_calls: None, tool_call_id: None,
                        },
                    ];

                    let response = match worker_client.chat_complete_no_gate(messages.clone(), vec![]).await {
                        Ok(r) => r,
                        Err(_) if is_worker_remote => {
                            match primary_client.as_ref().unwrap().chat_complete_no_gate(messages, vec![]).await {
                                Ok(r) => r,
                                Err(e) => {
                                    let out_path = sym_dir.join(format!("{}.md", state_key));
                                    let _ = fs::write(&out_path, format!("## {}\n\n_(error: {})_\n", tag.name, e));
                                    error_count.fetch_add(1, Ordering::SeqCst);
                                    tokio::task::yield_now().await;
                                    continue;
                                }
                            }
                        }
                        Err(_e) => {
                            // CRITICAL: Do NOT write error text to .md files — they become "documentation"
                            error_count.fetch_add(1, Ordering::SeqCst);
                            tokio::task::yield_now().await;
                            continue;
                        }
                    };

                    // Validate response before writing
                    let doc_text = response["choices"]
                        .get(0)
                        .and_then(|c| c.get("message"))
                        .and_then(|m| m.get("content"))
                        .and_then(|c| c.as_str())
                        .map(|s| s.trim().to_string());

                    let doc_text = match doc_text {
                        Some(text) if !text.is_empty() && !text.starts_with("Code:") && !text.starts_with("Error:") => {
                            sanitize_surrogates(&text)
                        }
                        Some(_text) => {
                            // LLM returned garbage — skip this symbol
                            error_count.fetch_add(1, Ordering::SeqCst);
                            tokio::task::yield_now().await;
                            continue;
                        }
                        None => {
                            error_count.fetch_add(1, Ordering::SeqCst);
                            tokio::task::yield_now().await;
                            continue;
                        }
                    };

                    // Scan generated docs for injection patterns (paranoid but safe)
                    let doc_text = if let Some(warning) = scan_for_injection(&doc_text) {
                        format!("{}\n\n{}", warning, doc_text)
                    } else {
                        doc_text
                    };

                    let out_path = sym_dir.join(format!("{}.md", state_key));
                    let final_text = {
                        let rel_file = normalize_rel_path(&root, &file_path);
                        let current = SymbolKey {
                            file: rel_file.clone(),
                            name: tag.name.clone(),
                            line: tag.line,
                            kind: tag.kind.clone(),
                        };

                        let mut targets: Vec<SeeAlsoTarget> = Vec::new();
                        match see_also_mode {
                            SeeAlsoMode::None => {}
                            SeeAlsoMode::Auto => {
                                targets.extend(auto_see_also(
                                    &current,
                                    &all_tags,
                                    &doc_root,
                                    &root,
                                    &file_path,
                                    &snippet,
                                    see_also_max,
                                ));
                            }
                            SeeAlsoMode::Curated | SeeAlsoMode::Both => {
                                if matches!(see_also_mode, SeeAlsoMode::Both) {
                                    targets.extend(auto_see_also(
                                        &current,
                                        &all_tags,
                                        &doc_root,
                                        &root,
                                        &file_path,
                                        &snippet,
                                        see_also_max,
                                    ));
                                }

                                if let Some(cur_entry) = select_curated_symbol(&curation, &current) {
                                    match resolve_curated_targets(cur_entry, &symbol_index) {
                                        Ok(mut curated_targets) => {
                                            let mode = cur_entry
                                                .mode
                                                .as_deref()
                                                .unwrap_or(curation_mode_default.as_str())
                                                .to_ascii_lowercase();
                                            if mode == "replace" {
                                                targets = curated_targets;
                                            } else {
                                                targets.append(&mut curated_targets);
                                            }
                                        }
                                        Err(e) => {
                                            append_error_log(&format!(
                                                "[document_codebase] see_also curation error for {}::{}@{}: {}",
                                                current.file, current.name, current.line, e
                                            ));
                                        }
                                    }
                                } else if matches!(see_also_mode, SeeAlsoMode::Curated) {
                                    // curated-only: do not fallback to auto; keep empty.
                                    targets.clear();
                                }
                            }
                        }

                        let mut seen: std::collections::HashSet<(String, String, usize)> = std::collections::HashSet::new();
                        targets.retain(|t| seen.insert((t.key.file.clone(), t.key.name.clone(), t.key.line)));
                        if targets.len() > see_also_max {
                            targets.truncate(see_also_max);
                        }

                        let block = if targets.is_empty() {
                            None
                        } else {
                            let mut owned: Vec<(String, std::path::PathBuf)> = Vec::new();
                            for t in targets.iter() {
                                let from_dir = out_path.parent().unwrap_or(&sym_dir);
                                let link = relative_path(from_dir, &t.doc_path);
                                owned.push((t.key.name.clone(), link));
                            }
                            let refs: Vec<(&str, &std::path::Path)> = owned
                                .iter()
                                .map(|(l, p)| (l.as_str(), p.as_path()))
                                .collect();
                            Some(build_see_also_block(&refs, see_also_max))
                        };

                        upsert_see_also_block(&doc_text, block.as_deref())
                    };

                    if let Err(_e) = fs::write(&out_path, &final_text) {
                        error_count.fetch_add(1, Ordering::SeqCst);
                        tokio::task::yield_now().await;
                        continue;
                    }

                    completed.insert(state_key);
                    done_count.fetch_add(1, Ordering::SeqCst);
                    let state = serde_json::json!({ "completed": completed.iter().collect::<Vec<_>>() });
                    if let Ok(json) = serde_json::to_string_pretty(&state) {
                        fs::write(&state_path, json).ok();
                    }

                    // Publish progress event
                    if let Some(ref bus) = bus {
                        let completed_total = done_count.load(Ordering::SeqCst) + initial_skip;
                        let _ = bus.publish(crate::app_core::events::AppEvent::System(
                            crate::app_core::events::SystemEvent::DocumentationProgress {
                                total_files: file_symbols_count,
                                completed_files: 0, // computed at end
                                current_file: relative.to_string_lossy().to_string(),
                                current_symbol: tag.name.clone(),
                                total_symbols,
                                completed_symbols: completed_total,
                                elapsed_ms: file_start.elapsed().as_millis() as u64,
                            }
                        ));
                    }

                    tokio::task::yield_now().await;
                }
            });

            join_handles.push(handle);
        }

        // Wait for all parallel tasks
        for handle in join_handles {
            let _ = handle.await;
        }

        let module_summary_report = if module_summaries {
            generate_module_summaries(
                &root,
                &doc_root,
                &file_symbols,
                &worker_client,
                primary_client.as_ref(),
                is_worker_remote,
                module_summary_force,
                module_summaries_recursive,
            )
            .await
        } else {
            ModuleSummaryGenerationReport::default()
        };

        let pruned_files = prune_broken_see_also_links(&doc_root);
        let total_ms = overall_start.elapsed().as_millis() as u64;
        let done = done_count.load(Ordering::SeqCst);
        let errors = error_count.load(Ordering::SeqCst) + module_summary_report.errors;
        let skipped = skip_count.load(Ordering::SeqCst);

        // Publish completion event
        if let Some(ref bus) = self.event_bus {
            let _ = bus.publish(crate::app_core::events::AppEvent::System(
                crate::app_core::events::SystemEvent::DocumentationCompleted {
                    documented: done,
                    skipped,
                    errors,
                    total_ms,
                }
            ));
        }

        // Persist summary for UI startup display.
        let summary_json = serde_json::json!({
            "documented": done + skipped,
            "total": total_symbols,
        });
        if let Ok(json) = serde_json::to_string_pretty(&summary_json) {
            let _ = fs::write(doc_root.join(".summary.json"), json);
        }

        let broken_note = if broken_docs.is_empty() {
            String::new()
        } else {
            format!(" {} broken (state recorded but .md missing: {}).", broken_docs.len(), broken_docs.join(", "))
        };
        let summary_note = if module_summaries {
            format!(
                " Module summaries: {} generated, {} skipped, crate_summary={}{}.",
                module_summary_report.generated_modules,
                module_summary_report.skipped_modules,
                if module_summary_report.generated_crate_summary {
                    "generated"
                } else if module_summary_report.skipped_crate_summary {
                    "skipped"
                } else {
                    "not_requested"
                },
                if module_summary_report.errors == 0 {
                    String::new()
                } else {
                    format!(", summary_errors={}", module_summary_report.errors)
                }
            )
        } else {
            String::new()
        };
        let pruned_note = if pruned_files > 0 {
            format!(" Pruned broken See-also links in {} .md files.", pruned_files)
        } else {
            String::new()
        };
        Ok(format!(
            "Done. {} files scanned. {} symbols: {} documented, {} skipped (already done), {} errors.{}{}{} Output: {}. Time: {:.1}s",
            file_symbols.len(),
            total_symbols,
            done,
            skipped,
            errors,
            broken_note,
            summary_note,
            pruned_note,
            doc_root.display(),
            total_ms as f64 / 1000.0
        ))
    }
}
