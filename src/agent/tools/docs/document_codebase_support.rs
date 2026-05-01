fn normalize_rel_path(root: &std::path::Path, file_path: &std::path::Path) -> String {
    file_path
        .strip_prefix(root)
        .unwrap_or(file_path)
        .to_string_lossy()
        .to_string()
}

fn sym_dir_for_file(
    doc_root: &std::path::Path,
    root: &std::path::Path,
    file_path: &std::path::Path,
) -> std::path::PathBuf {
    let relative = file_path.strip_prefix(root).unwrap_or(file_path);
    let rel_dir = relative
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let source_stem = file_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();
    if rel_dir.is_empty() {
        doc_root.join(&source_stem)
    } else {
        doc_root.join(&rel_dir).join(&source_stem)
    }
}

fn state_key_for_symbol(name: &str, _line: usize) -> String {
    name.to_string()
}

fn stable_symbol_names_for_file(
    tags: &[crate::indexer::Tag],
) -> std::collections::BTreeMap<(String, usize), String> {
    use std::collections::{BTreeMap, BTreeSet};

    let mut groups: BTreeMap<String, Vec<&crate::indexer::Tag>> = BTreeMap::new();
    for t in tags {
        groups.entry(t.name.clone()).or_default().push(t);
    }

    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut out: BTreeMap<(String, usize), String> = BTreeMap::new();

    for (name, mut group) in groups {
        group.sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.kind.cmp(&b.kind)));
        for (idx, t) in group.iter().enumerate() {
            let mut n = idx + 1;
            let mut candidate = if n == 1 {
                name.clone()
            } else {
                format!("{}_{}", name, n)
            };
            while used.contains(&candidate) {
                n += 1;
                candidate = format!("{}_{}", name, n);
            }
            used.insert(candidate.clone());
            out.insert((t.name.clone(), t.line), candidate);
        }
    }

    out
}

fn stable_name_for_tag(
    stable_names: &std::collections::BTreeMap<(String, usize), String>,
    tag: &crate::indexer::Tag,
) -> String {
    stable_names
        .get(&(tag.name.clone(), tag.line))
        .cloned()
        .unwrap_or_else(|| tag.name.clone())
}

fn relative_path(from_dir: &std::path::Path, to_path: &std::path::Path) -> std::path::PathBuf {
    let from = from_dir.components().collect::<Vec<_>>();
    let to = to_path.components().collect::<Vec<_>>();
    let mut i = 0usize;
    while i < from.len() && i < to.len() && from[i] == to[i] {
        i += 1;
    }
    let mut out = std::path::PathBuf::new();
    for _ in i..from.len() {
        out.push("..");
    }
    for c in to.iter().skip(i) {
        out.push(c.as_os_str());
    }
    if out.as_os_str().is_empty() {
        std::path::PathBuf::from(".")
    } else {
        out
    }
}

fn build_see_also_block(entries: &[(&str, &std::path::Path)], max: usize) -> String {
    let mut out = String::new();
    out.push_str("<!-- OMEN:SEE_ALSO:BEGIN -->\n");
    out.push_str("**See also:**\n");
    for (label, link_path) in entries.iter().take(max) {
        let p = link_path.to_string_lossy();
        out.push_str(&format!("- [{}]({})\n", label, p));
    }
    out.push_str("<!-- OMEN:SEE_ALSO:END -->\n");
    out
}

fn upsert_see_also_block(doc_text: &str, block: Option<&str>) -> String {
    let begin = "<!-- OMEN:SEE_ALSO:BEGIN -->";
    let end = "<!-- OMEN:SEE_ALSO:END -->";

    let mut base = doc_text.to_string();
    if let (Some(bi), Some(ei)) = (base.find(begin), base.find(end)) {
        let end_idx = ei + end.len();
        base.replace_range(bi..end_idx, "");
        base = base.trim().to_string();
        base.push('\n');
        base.push('\n');
    }

    if let Some(b) = block {
        if !base.ends_with('\n') {
            base.push('\n');
        }
        if !base.ends_with("\n\n") {
            base.push('\n');
        }
        base.push_str(b);
    }

    base.trim().to_string() + "\n"
}

pub(super) fn prune_broken_see_also_links(doc_root: &std::path::Path) -> usize {
    let begin = "<!-- OMEN:SEE_ALSO:BEGIN -->";
    let end = "<!-- OMEN:SEE_ALSO:END -->";
    let mut files_modified = 0usize;

    let walker = ignore::WalkBuilder::new(doc_root).standard_filters(false).build();
    for entry in walker.flatten() {
        if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) { continue; }
        let path = entry.path();
        if path.extension().and_then(|x| x.to_str()) != Some("md") { continue; }

        let Ok(content) = fs::read_to_string(path) else { continue };
        let Some(bi) = content.find(begin) else { continue };
        let Some(ei) = content.find(end) else { continue };
        if ei <= bi { continue; }

        let block_text = &content[bi + begin.len()..ei];
        let dir = path.parent().unwrap_or(doc_root);

        let mut kept: Vec<(String, String)> = Vec::new();
        let mut total = 0usize;
        for line in block_text.lines() {
            let t = line.trim();
            if !t.starts_with("- [") { continue; }
            total += 1;
            if let Some((label, link)) = parse_md_link_entry(t) {
                if dir.join(&link).exists() {
                    kept.push((label, link));
                }
            }
        }

        if kept.len() == total { continue; }

        let new_block = if kept.is_empty() {
            None
        } else {
            let mut s = format!("{}\n**See also:**\n", begin);
            for (label, link) in &kept {
                s.push_str(&format!("- [{}]({})\n", label, link));
            }
            s.push_str(end);
            s.push('\n');
            Some(s)
        };

        let updated = upsert_see_also_block(&content, new_block.as_deref());
        if fs::write(path, updated).is_ok() {
            files_modified += 1;
        }
    }
    files_modified
}

fn parse_md_link_entry(s: &str) -> Option<(String, String)> {
    let s = s.strip_prefix("- [")?;
    let bracket_close = s.find(']')?;
    let label = s[..bracket_close].to_string();
    let rest = s[bracket_close + 1..].strip_prefix('(')?;
    let paren_close = rest.find(')')?;
    Some((label, rest[..paren_close].to_string()))
}

fn build_document_user_msg(
    representation: CodeRepresentation,
    tag_kind: &str,
    tag_name: &str,
    relative_display: &str,
    start_line: usize,
    end_line: usize,
    ext: &str,
    snippet: &str,
    snippet_ast_nit: Option<(String, crate::indexer::AstNitStats)>,
) -> String {
    let mut user_msg = format!(
        "Document the following {} `{}` from `{}` (lines {}–{}).\n",
        tag_kind, tag_name, relative_display, start_line, end_line
    );

    match representation {
        CodeRepresentation::Code => {
            user_msg.push_str(&format!("\n```{}\n{}\n```\n", ext, snippet.trim()));
        }
        CodeRepresentation::AstNit => {
            if let Some((ast, stats)) = snippet_ast_nit {
                user_msg.push_str(&format!(
                    "\nAST(NIT)-inspired serialization of the snippet (nodes_emitted={}, truncated_by_nodes={}, truncated_by_chars={}):\n\n```ast-nit\n{}\n```\n",
                    stats.nodes_emitted,
                    stats.truncated_by_nodes,
                    stats.truncated_by_chars,
                    ast
                ));
            } else {
                user_msg.push_str(&format!("\n```{}\n{}\n```\n", ext, snippet.trim()));
            }
        }
        CodeRepresentation::Hybrid => {
            user_msg.push_str(&format!("\n```{}\n{}\n```\n", ext, snippet.trim()));
            if let Some((ast, stats)) = snippet_ast_nit {
                user_msg.push_str(&format!(
                    "\nAST(NIT)-inspired serialization of the snippet (nodes_emitted={}, truncated_by_nodes={}, truncated_by_chars={}):\n\n```ast-nit\n{}\n```\n",
                    stats.nodes_emitted,
                    stats.truncated_by_nodes,
                    stats.truncated_by_chars,
                    ast
                ));
            }
        }
    }

    user_msg
}

#[derive(Debug, Clone)]
struct ModuleSymbolDoc {
    name: String,
    kind: String,
    summary: String,
    doc_path: std::path::PathBuf,
}

#[derive(Debug, Clone)]
struct ModuleSummaryPlan {
    module_path: String,
    summary_dir: std::path::PathBuf,
    summary_path: std::path::PathBuf,
    state_path: std::path::PathBuf,
    source_files: Vec<String>,
    dependencies: Vec<String>,
    symbols: Vec<ModuleSymbolDoc>,
    input_hashes: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default)]
struct ModuleSummaryGenerationReport {
    generated_modules: usize,
    skipped_modules: usize,
    generated_crate_summary: bool,
    skipped_crate_summary: bool,
    errors: usize,
}

fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").trim().to_string()
}

fn escape_md_table(text: &str) -> String {
    collapse_ws(text).replace('|', "\\|")
}

fn first_sentence(text: &str) -> String {
    let flat = collapse_ws(text);
    if flat.is_empty() {
        return String::new();
    }
    let mut sentence = String::new();
    for ch in flat.chars() {
        sentence.push(ch);
        if matches!(ch, '.' | '!' | '?') {
            break;
        }
    }
    let sentence = sentence.trim().to_string();
    if sentence.is_empty() {
        flat
    } else {
        sentence
    }
}

fn extract_markdown_section(markdown: &str, heading: &str) -> Option<String> {
    let target = format!("## {}", heading);
    let mut capture = false;
    let mut lines = Vec::new();
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed == target {
            capture = true;
            continue;
        }
        if capture && trimmed.starts_with("## ") {
            break;
        }
        if capture {
            lines.push(line);
        }
    }

    let text = lines.join("\n").trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

fn extract_description_section(doc_text: &str) -> Option<String> {
    let mut capture = false;
    let mut in_fence = false;
    let mut lines = Vec::new();

    for line in doc_text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }

        if trimmed == "**Description:**" {
            capture = true;
            continue;
        }

        if capture && !in_fence && trimmed.starts_with("**") && trimmed.ends_with("**") {
            break;
        }

        if capture {
            if trimmed.is_empty() {
                if !lines.is_empty() {
                    break;
                }
                continue;
            }
            lines.push(trimmed.to_string());
        }
    }

    let text = collapse_ws(&lines.join(" "));
    if text.is_empty() { None } else { Some(text) }
}

fn extract_first_non_heading_paragraph(markdown: &str) -> Option<String> {
    let mut in_fence = false;
    let mut lines = Vec::new();

    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence
            || trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with("**")
            || trimmed.starts_with("- ")
            || trimmed.starts_with("|")
        {
            if !lines.is_empty() {
                break;
            }
            continue;
        }
        lines.push(trimmed.to_string());
    }

    let text = collapse_ws(&lines.join(" "));
    if text.is_empty() { None } else { Some(text) }
}

fn extract_symbol_doc_summary(doc_text: &str) -> String {
    extract_description_section(doc_text)
        .or_else(|| extract_first_non_heading_paragraph(doc_text))
        .unwrap_or_else(|| "No summary available.".to_string())
}

fn default_documentation_root(root: &std::path::Path) -> std::path::PathBuf {
    let root_candidate = root.join("DOCUMENTATION");
    if root_candidate.exists() {
        return root_candidate;
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("DOCUMENTATION");
        if candidate.exists() {
            return candidate;
        }
    }
    root_candidate
}

fn load_module_summary_index(
    root: &std::path::Path,
) -> std::collections::BTreeMap<String, String> {
    let doc_root = default_documentation_root(root);
    if !doc_root.exists() {
        return std::collections::BTreeMap::new();
    }

    let mut out = std::collections::BTreeMap::new();
    let walker = ignore::WalkBuilder::new(&doc_root).standard_filters(true).build();
    for entry in walker.flatten() {
        if !entry.file_type().map(|ft| ft.is_file()).unwrap_or(false) {
            continue;
        }
        if entry.path().file_name().and_then(|name| name.to_str()) != Some("_module_summary.md") {
            continue;
        }

        let module_dir = entry.path().parent().unwrap_or(&doc_root);
        let module_key = module_dir
            .strip_prefix(&doc_root)
            .ok()
            .map(|path| path.to_string_lossy().to_string())
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| ".".to_string());

        let Ok(text) = fs::read_to_string(entry.path()) else {
            continue;
        };
        let summary = extract_markdown_section(&text, "Purpose")
            .map(|section| first_sentence(&section))
            .unwrap_or_else(|| first_sentence(&text));
        if !summary.is_empty() {
            out.insert(module_key, summary);
        }
    }

    out
}

fn module_key_for_file(path: &str) -> String {
    std::path::Path::new(path)
        .parent()
        .map(|parent| parent.to_string_lossy().to_string())
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| ".".to_string())
}

fn format_module_summary_annotation(module_key: &str, summary: &str) -> String {
    format!("[module] {} — {}", module_key, summary)
}

fn annotate_repo_map_text(
    root: &std::path::Path,
    map: &str,
    summaries: &std::collections::BTreeMap<String, String>,
) -> String {
    if summaries.is_empty() || map.trim().is_empty() {
        return map.to_string();
    }

    let mut out = String::new();
    let mut last_module: Option<String> = None;

    for line in map.lines() {
        out.push_str(line);
        out.push('\n');

        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("  ") || !trimmed.ends_with(':') {
            continue;
        }

        let file_path = trimmed.trim_end_matches(':');
        let rel_path = std::path::Path::new(file_path)
            .strip_prefix(root)
            .unwrap_or_else(|_| std::path::Path::new(file_path))
            .to_string_lossy()
            .to_string();
        let module_key = module_key_for_file(&rel_path);
        if last_module.as_deref() == Some(module_key.as_str()) {
            continue;
        }
        if let Some(summary) = summaries.get(&module_key) {
            out.push_str("  ");
            out.push_str(&format_module_summary_annotation(&module_key, summary));
            out.push('\n');
            last_module = Some(module_key);
        }
    }

    out
}

fn normalize_dependency_label(path: &str) -> String {
    let parts: Vec<&str> = path
        .split("::")
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        return path.trim().to_string();
    }

    if parts[0] == "crate" {
        return parts.into_iter().take(2).collect::<Vec<_>>().join("::");
    }
    if parts[0] == "std" || parts[0] == "tokio" {
        return parts.into_iter().take(2).collect::<Vec<_>>().join("::");
    }
    parts[0].to_string()
}

fn extract_rust_use_dependencies(content: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let mut current = String::new();
    let mut collecting = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.starts_with("use ") || line.starts_with("pub use ") {
            current.clear();
            current.push_str(line);
            collecting = !line.ends_with(';');
        } else if collecting {
            current.push(' ');
            current.push_str(line);
            collecting = !line.ends_with(';');
        } else {
            continue;
        }

        if collecting {
            continue;
        }

        let use_line = current
            .strip_prefix("pub use ")
            .or_else(|| current.strip_prefix("use "))
            .unwrap_or(current.as_str())
            .trim_end_matches(';')
            .trim();

        let base = use_line
            .split('{')
            .next()
            .unwrap_or(use_line)
            .trim_end_matches("::*")
            .trim();

        if !base.is_empty() {
            out.insert(normalize_dependency_label(base));
        }
    }

    out
}

fn extract_c_family_dependencies(content: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if !line.starts_with("#include") {
            continue;
        }
        if let Some(start) = line.find('"').or_else(|| line.find('<')) {
            let end_char = if line.as_bytes()[start] as char == '"' { '"' } else { '>' };
            if let Some(end) = line[start + 1..].find(end_char) {
                let dep = &line[start + 1..start + 1 + end];
                if !dep.trim().is_empty() {
                    out.insert(dep.trim().to_string());
                }
            }
        }
    }
    out
}

fn extract_source_dependencies(
    file_path: &std::path::Path,
    content: &str,
) -> std::collections::BTreeSet<String> {
    match file_path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "rs" => extract_rust_use_dependencies(content),
        "c" | "h" | "hpp" | "cpp" | "cc" | "ino" => extract_c_family_dependencies(content),
        _ => std::collections::BTreeSet::new(),
    }
}

fn render_module_components_table(plan: &ModuleSummaryPlan) -> String {
    let mut out = String::from("| Name | Kind | Role |\n|------|------|------|\n");
    for symbol in &plan.symbols {
        let rel_link = relative_path(&plan.summary_dir, &symbol.doc_path);
        out.push_str(&format!(
            "| [`{}`]({}) | `{}` | {} |\n",
            symbol.name,
            rel_link.to_string_lossy(),
            symbol.kind,
            escape_md_table(&symbol.summary)
        ));
    }
    out
}

fn render_dependencies_section(dependencies: &[String]) -> String {
    if dependencies.is_empty() {
        return "- None extracted.\n".to_string();
    }
    let mut out = String::new();
    for dep in dependencies {
        out.push_str(&format!("- `{}`\n", dep));
    }
    out
}

fn default_module_purpose(plan: &ModuleSummaryPlan) -> String {
    let file_count = plan.source_files.len();
    let symbol_count = plan.symbols.len();
    let lead = plan
        .symbols
        .iter()
        .take(3)
        .map(|symbol| format!("`{}`", symbol.name))
        .collect::<Vec<_>>()
        .join(", ");
    if lead.is_empty() {
        format!(
            "This module groups {} source file(s) under `{}`.",
            file_count, plan.module_path
        )
    } else {
        format!(
            "This module groups {} documented symbol(s) across {} source file(s) under `{}`, centered on {}.",
            symbol_count, file_count, plan.module_path, lead
        )
    }
}

fn default_module_architecture(plan: &ModuleSummaryPlan) -> String {
    let component_line = plan
        .symbols
        .iter()
        .take(5)
        .map(|symbol| format!("`{}` ({})", symbol.name, symbol.kind))
        .collect::<Vec<_>>()
        .join(", ");
    let dep_line = if plan.dependencies.is_empty() {
        "Dependencies could not be inferred from imports.".to_string()
    } else {
        format!("Key dependencies include {}.", plan.dependencies.iter().map(|dep| format!("`{}`", dep)).collect::<Vec<_>>().join(", "))
    };
    if component_line.is_empty() {
        dep_line
    } else {
        format!("Key components include {}. {}", component_line, dep_line)
    }
}

fn default_module_entry_points(plan: &ModuleSummaryPlan) -> String {
    let entry_points = plan
        .symbols
        .iter()
        .take(6)
        .map(|symbol| format!("`{}`", symbol.name))
        .collect::<Vec<_>>()
        .join(", ");
    if entry_points.is_empty() {
        "See the Key Components table for the available documented API surface.".to_string()
    } else {
        format!("Primary documented entry points include {}.", entry_points)
    }
}

fn parse_module_narrative(text: &str, plan: &ModuleSummaryPlan) -> (String, String, String) {
    let purpose = extract_markdown_section(text, "Purpose")
        .map(|section| collapse_ws(&section))
        .filter(|section| !section.is_empty())
        .unwrap_or_else(|| default_module_purpose(plan));
    let architecture = extract_markdown_section(text, "Architecture")
        .map(|section| collapse_ws(&section))
        .filter(|section| !section.is_empty())
        .unwrap_or_else(|| default_module_architecture(plan));
    let entry_points = extract_markdown_section(text, "Entry Points")
        .map(|section| collapse_ws(&section))
        .filter(|section| !section.is_empty())
        .unwrap_or_else(|| default_module_entry_points(plan));
    (purpose, architecture, entry_points)
}

fn render_module_summary_markdown(
    plan: &ModuleSummaryPlan,
    purpose: &str,
    architecture: &str,
    entry_points: &str,
) -> String {
    format!(
        "# Module: `{module}`\n\n## Purpose\n{purpose}\n\n## Architecture\n{architecture}\n\n## Key Components\n\n{components}\n## Dependencies\n{dependencies}\n\n## Entry Points\n{entry_points}\n",
        module = plan.module_path,
        purpose = purpose.trim(),
        architecture = architecture.trim(),
        components = render_module_components_table(plan),
        dependencies = render_dependencies_section(&plan.dependencies),
        entry_points = entry_points.trim(),
    )
}

fn module_summary_state_matches(
    state_path: &std::path::Path,
    summary_path: &std::path::Path,
    input_hashes: &std::collections::BTreeMap<String, String>,
) -> bool {
    if !state_path.exists() || !summary_path.exists() {
        return false;
    }
    let Ok(text) = fs::read_to_string(state_path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    let Some(stored) = value.get("input_hashes").and_then(|v| v.as_object()) else {
        return false;
    };
    if stored.len() != input_hashes.len() {
        return false;
    }
    input_hashes.iter().all(|(key, hash)| {
        stored
            .get(key)
            .and_then(|value| value.as_str())
            .map(|value| value == hash)
            .unwrap_or(false)
    })
}

fn write_summary_state(
    state_path: &std::path::Path,
    input_hashes: &std::collections::BTreeMap<String, String>,
) -> Result<()> {
    let state = serde_json::json!({
        "input_hashes": input_hashes,
        "generated_at": chrono::Utc::now().to_rfc3339(),
    });
    fs::write(state_path, serde_json::to_string_pretty(&state)?)?;
    Ok(())
}

async fn complete_markdown_text(
    worker_client: &crate::llm::openai_compat::OpenAiCompatClient,
    primary_client: Option<&crate::llm::openai_compat::OpenAiCompatClient>,
    is_worker_remote: bool,
    messages: Vec<crate::llm::Message>,
) -> Option<String> {
    let worker = worker_client.chat_complete_no_gate(messages.clone(), vec![]).await;
    let response = match worker {
        Ok(response) => Some(response),
        Err(_) if is_worker_remote => match primary_client {
            Some(client) => client.chat_complete_no_gate(messages, vec![]).await.ok(),
            None => None,
        },
        Err(_) => None,
    }?;

    response["choices"]
        .get(0)
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(|content| content.as_str())
        .map(sanitize_surrogates)
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn build_module_summary_prompt(plan: &ModuleSummaryPlan) -> Vec<crate::llm::Message> {
    let symbol_inventory = plan
        .symbols
        .iter()
        .map(|symbol| format!("- {} ({}) — {}", symbol.name, symbol.kind, symbol.summary))
        .collect::<Vec<_>>()
        .join("\n");
    let file_list = plan
        .source_files
        .iter()
        .map(|file| format!("- {}", file))
        .collect::<Vec<_>>()
        .join("\n");
    let dependency_list = if plan.dependencies.is_empty() {
        "- None extracted".to_string()
    } else {
        plan
            .dependencies
            .iter()
            .map(|dep| format!("- {}", dep))
            .collect::<Vec<_>>()
            .join("\n")
    };

    vec![
        crate::llm::Message {
            role: "system".to_string(),
            content: "You write concise module orientation notes. Return exactly these Markdown sections and no others:\n## Purpose\n## Architecture\n## Entry Points\nUse only the supplied file list, symbol inventory, and dependencies. Be concrete and do not invent symbols.".to_string(),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        },
        crate::llm::Message {
            role: "user".to_string(),
            content: format!(
                "Module path: `{}`\n\nSource files:\n{}\n\nDocumented symbols:\n{}\n\nDependencies:\n{}\n",
                plan.module_path, file_list, symbol_inventory, dependency_list
            ),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        },
    ]
}

fn collect_module_summary_plans(
    root: &std::path::Path,
    doc_root: &std::path::Path,
    file_symbols: &[(std::path::PathBuf, Vec<crate::indexer::Tag>)],
) -> Vec<ModuleSummaryPlan> {
    use std::collections::{BTreeMap, BTreeSet};

    let mut plans: BTreeMap<String, ModuleSummaryPlan> = BTreeMap::new();

    for (file_path, tags) in file_symbols {
        let Ok(content) = fs::read_to_string(file_path) else {
            continue;
        };
        let rel_file = normalize_rel_path(root, file_path);
        let module_rel = file_path
            .strip_prefix(root)
            .ok()
            .and_then(|path| path.parent())
            .map(|path| path.to_string_lossy().to_string())
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| ".".to_string());
        let summary_dir = if module_rel == "." {
            doc_root.to_path_buf()
        } else {
            doc_root.join(&module_rel)
        };

        let entry = plans.entry(module_rel.clone()).or_insert_with(|| ModuleSummaryPlan {
            module_path: module_rel.clone(),
            summary_dir: summary_dir.clone(),
            summary_path: summary_dir.join("_module_summary.md"),
            state_path: summary_dir.join("_module_summary.state.json"),
            source_files: Vec::new(),
            dependencies: Vec::new(),
            symbols: Vec::new(),
            input_hashes: BTreeMap::new(),
        });

        if !entry.source_files.contains(&rel_file) {
            entry.source_files.push(rel_file.clone());
        }

        let stable_names = stable_symbol_names_for_file(tags);
        let sym_dir = sym_dir_for_file(doc_root, root, file_path);
        for tag in tags {
            let stable_name = stable_name_for_tag(&stable_names, tag);
            let doc_path = sym_dir.join(format!("{}.md", state_key_for_symbol(&stable_name, tag.line)));
            if !doc_path.exists() {
                continue;
            }
            let Ok(doc_text) = fs::read_to_string(&doc_path) else {
                continue;
            };

            let rel_doc_path = doc_path
                .strip_prefix(doc_root)
                .unwrap_or(&doc_path)
                .to_string_lossy()
                .to_string();

            entry.input_hashes.insert(rel_doc_path, compute_hash(&doc_text));
            entry.symbols.push(ModuleSymbolDoc {
                name: tag.name.clone(),
                kind: tag.kind.clone(),
                summary: extract_symbol_doc_summary(&doc_text),
                doc_path,
            });
        }

        let mut deps: BTreeSet<String> = entry.dependencies.iter().cloned().collect();
        deps.extend(extract_source_dependencies(file_path, &content));
        entry.dependencies = deps.into_iter().collect();
    }

    let mut out: Vec<ModuleSummaryPlan> = plans
        .into_values()
        .filter(|plan| !plan.symbols.is_empty())
        .collect();

    for plan in &mut out {
        plan.source_files.sort();
        plan.dependencies.sort();
        plan.symbols
            .sort_by(|left, right| left.kind.cmp(&right.kind).then_with(|| left.name.cmp(&right.name)));
    }

    out
}

#[derive(Debug, Clone)]
struct CrateSummaryModule {
    module_path: String,
    summary_path: std::path::PathBuf,
    summary_role: String,
}

fn collect_crate_summary_modules(
    doc_root: &std::path::Path,
    module_plans: &[ModuleSummaryPlan],
) -> (
    Vec<CrateSummaryModule>,
    std::collections::BTreeMap<String, String>,
) {
    let mut modules = Vec::new();
    let mut input_hashes = std::collections::BTreeMap::new();

    for plan in module_plans {
        if !plan.summary_path.exists() {
            continue;
        }
        let Ok(summary_text) = fs::read_to_string(&plan.summary_path) else {
            continue;
        };
        let rel_path = plan
            .summary_path
            .strip_prefix(doc_root)
            .unwrap_or(&plan.summary_path)
            .to_string_lossy()
            .to_string();
        input_hashes.insert(rel_path, compute_hash(&summary_text));
        let summary_role = extract_markdown_section(&summary_text, "Purpose")
            .map(|section| first_sentence(&section))
            .unwrap_or_else(|| first_sentence(&summary_text));
        modules.push(CrateSummaryModule {
            module_path: plan.module_path.clone(),
            summary_path: plan.summary_path.clone(),
            summary_role,
        });
    }

    modules.sort_by(|left, right| left.module_path.cmp(&right.module_path));
    (modules, input_hashes)
}

fn default_crate_purpose(modules: &[CrateSummaryModule]) -> String {
    format!(
        "This crate-level summary orients {} documented module(s) generated by `document_codebase`.",
        modules.len()
    )
}

fn default_crate_architecture(modules: &[CrateSummaryModule]) -> String {
    let sample = modules
        .iter()
        .take(4)
        .map(|module| format!("`{}`", module.module_path))
        .collect::<Vec<_>>()
        .join(", ");
    if sample.is_empty() {
        "See the Key Modules table for the available summaries.".to_string()
    } else {
        format!("The documented architecture is organized around module summaries for {}.", sample)
    }
}

fn default_crate_entry_points(modules: &[CrateSummaryModule]) -> String {
    let roots = modules
        .iter()
        .take(6)
        .map(|module| format!("`{}`", module.module_path))
        .collect::<Vec<_>>()
        .join(", ");
    if roots.is_empty() {
        "Consult the module summaries for the available entry points.".to_string()
    } else {
        format!("Start with the summaries for {}.", roots)
    }
}

fn parse_crate_narrative(text: &str, modules: &[CrateSummaryModule]) -> (String, String, String) {
    let purpose = extract_markdown_section(text, "Purpose")
        .map(|section| collapse_ws(&section))
        .filter(|section| !section.is_empty())
        .unwrap_or_else(|| default_crate_purpose(modules));
    let architecture = extract_markdown_section(text, "Architecture")
        .map(|section| collapse_ws(&section))
        .filter(|section| !section.is_empty())
        .unwrap_or_else(|| default_crate_architecture(modules));
    let entry_points = extract_markdown_section(text, "Entry Points")
        .map(|section| collapse_ws(&section))
        .filter(|section| !section.is_empty())
        .unwrap_or_else(|| default_crate_entry_points(modules));
    (purpose, architecture, entry_points)
}

fn render_crate_key_modules_table(
    modules: &[CrateSummaryModule],
    doc_root: &std::path::Path,
) -> String {
    let mut out = String::from("| Module | Role |\n|--------|------|\n");
    for module in modules {
        let link = relative_path(doc_root, &module.summary_path);
        out.push_str(&format!(
            "| [`{}`]({}) | {} |\n",
            module.module_path,
            link.to_string_lossy(),
            escape_md_table(&module.summary_role)
        ));
    }
    out
}

fn render_crate_summary_markdown(
    doc_root: &std::path::Path,
    modules: &[CrateSummaryModule],
    purpose: &str,
    architecture: &str,
    entry_points: &str,
) -> String {
    format!(
        "# Crate Summary\n\n## Purpose\n{purpose}\n\n## Architecture\n{architecture}\n\n## Key Modules\n\n{key_modules}\n## Entry Points\n{entry_points}\n",
        purpose = purpose.trim(),
        architecture = architecture.trim(),
        key_modules = render_crate_key_modules_table(modules, doc_root),
        entry_points = entry_points.trim(),
    )
}

fn build_crate_summary_prompt(modules: &[CrateSummaryModule]) -> Vec<crate::llm::Message> {
    let module_inventory = modules
        .iter()
        .map(|module| format!("- {} — {}", module.module_path, module.summary_role))
        .collect::<Vec<_>>()
        .join("\n");

    vec![
        crate::llm::Message {
            role: "system".to_string(),
            content: "You write concise crate-level orientation notes. Return exactly these Markdown sections and no others:\n## Purpose\n## Architecture\n## Entry Points\nUse only the supplied module summaries and do not invent modules.".to_string(),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        },
        crate::llm::Message {
            role: "user".to_string(),
            content: format!("Documented modules:\n{}\n", module_inventory),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        },
    ]
}

async fn generate_module_summaries(
    root: &std::path::Path,
    doc_root: &std::path::Path,
    file_symbols: &[(std::path::PathBuf, Vec<crate::indexer::Tag>)],
    worker_client: &crate::llm::openai_compat::OpenAiCompatClient,
    primary_client: Option<&crate::llm::openai_compat::OpenAiCompatClient>,
    is_worker_remote: bool,
    module_summary_force: bool,
    module_summaries_recursive: bool,
) -> ModuleSummaryGenerationReport {
    let mut report = ModuleSummaryGenerationReport::default();
    let module_plans = collect_module_summary_plans(root, doc_root, file_symbols);

    for plan in &module_plans {
        if !module_summary_force
            && module_summary_state_matches(&plan.state_path, &plan.summary_path, &plan.input_hashes)
        {
            report.skipped_modules += 1;
            continue;
        }

        if fs::create_dir_all(&plan.summary_dir).is_err() {
            report.errors += 1;
            continue;
        }

        let narrative = complete_markdown_text(
            worker_client,
            primary_client,
            is_worker_remote,
            build_module_summary_prompt(plan),
        )
        .await;

        let (purpose, architecture, entry_points) = narrative
            .as_deref()
            .map(|text| parse_module_narrative(text, plan))
            .unwrap_or_else(|| {
                (
                    default_module_purpose(plan),
                    default_module_architecture(plan),
                    default_module_entry_points(plan),
                )
            });

        let summary = render_module_summary_markdown(plan, &purpose, &architecture, &entry_points);
        if fs::write(&plan.summary_path, summary).is_err()
            || write_summary_state(&plan.state_path, &plan.input_hashes).is_err()
        {
            report.errors += 1;
            continue;
        }

        report.generated_modules += 1;
    }

    if !module_summaries_recursive {
        return report;
    }

    let (crate_modules, crate_input_hashes) = collect_crate_summary_modules(doc_root, &module_plans);
    if crate_modules.is_empty() {
        report.skipped_crate_summary = true;
        return report;
    }

    let crate_summary_path = doc_root.join("_crate_summary.md");
    let crate_state_path = doc_root.join("_crate_summary.state.json");
    if !module_summary_force
        && module_summary_state_matches(&crate_state_path, &crate_summary_path, &crate_input_hashes)
    {
        report.skipped_crate_summary = true;
        return report;
    }

    let narrative = complete_markdown_text(
        worker_client,
        primary_client,
        is_worker_remote,
        build_crate_summary_prompt(&crate_modules),
    )
    .await;

    let (purpose, architecture, entry_points) = narrative
        .as_deref()
        .map(|text| parse_crate_narrative(text, &crate_modules))
        .unwrap_or_else(|| {
            (
                default_crate_purpose(&crate_modules),
                default_crate_architecture(&crate_modules),
                default_crate_entry_points(&crate_modules),
            )
        });

    let summary = render_crate_summary_markdown(
        doc_root,
        &crate_modules,
        &purpose,
        &architecture,
        &entry_points,
    );
    if fs::write(&crate_summary_path, summary).is_err()
        || write_summary_state(&crate_state_path, &crate_input_hashes).is_err()
    {
        report.errors += 1;
    } else {
        report.generated_crate_summary = true;
    }

    report
}
