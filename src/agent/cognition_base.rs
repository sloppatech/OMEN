use crate::agent::tools::ToolRegistry;
use crate::llm::Message;
use sha2::{Digest, Sha256};

const MARKER: &str = "## Cognition Base (Deterministic)";

pub fn inject_if_missing(system_msg: &mut Message, tools: &ToolRegistry) {
    if system_msg.content.contains(MARKER) {
        return;
    }

    let section = build_section(tools);
    if section.trim().is_empty() {
        return;
    }

    system_msg.content.push_str("\n\n");
    system_msg.content.push_str(&section);
}

fn build_section(tools: &ToolRegistry) -> String {
    let adr_summary = summarize_adrs();
    let eval_lessons = summarize_eval_lessons();
    let tool_sigs = tool_signatures(tools);

    let mut body = String::new();
    body.push_str(MARKER);
    body.push('\n');

    body.push_str("- Scope: ADR index + tool signatures\n");
    body.push_str("- Note: `selfmod_apply` strategy=`git_worktree` requires a clean repo; use `selfmod_cleanup` to prune kept worktrees.\n");

    body.push_str("\n### ADRs\n");
    if adr_summary.is_empty() {
        body.push_str("- (adr/ not found)\n");
    } else {
        for l in adr_summary {
            body.push_str("- ");
            body.push_str(&l);
            body.push('\n');
        }
    }

    body.push_str("\n### Eval Lessons\n");
    if eval_lessons.is_empty() {
        body.push_str("- (no eval lessons persisted)\n");
    } else {
        for l in eval_lessons {
            body.push_str("- ");
            body.push_str(&l);
            body.push('\n');
        }
    }

    body.push_str("\n### Tools\n");
    if tool_sigs.is_empty() {
        body.push_str("- (no tool schemas)\n");
    } else {
        for l in tool_sigs {
            body.push_str("- ");
            body.push_str(&l);
            body.push('\n');
        }
    }

    let hash = short_hash(&body);
    let mut out = String::new();
    out.push_str(&format!("[COGNITION_BASE hash={}]\n", hash));
    out.push_str(&body);
    out
}

fn summarize_eval_lessons() -> Vec<String> {
    crate::evals::load_cognition_lessons_sync(8)
        .into_iter()
        .map(|lesson| {
            format!(
                "{} [{} {}]",
                lesson.text, lesson.source_id, lesson.source_run_id
            )
        })
        .collect()
}

fn short_hash(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{:02x}", b));
    }
    out[..12].to_string()
}

fn summarize_adrs() -> Vec<String> {
    let Ok(cwd) = std::env::current_dir() else {
        return Vec::new();
    };
    let adr_dir = cwd.join("adr");
    if !adr_dir.is_dir() {
        return Vec::new();
    }

    let mut files: Vec<std::path::PathBuf> = Vec::new();
    let Ok(rd) = std::fs::read_dir(&adr_dir) else {
        return Vec::new();
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("md") {
            files.push(p);
        }
    }
    files.sort();

    let mut out: Vec<String> = Vec::new();
    for p in files {
        // Deterministic, bounded extraction: title + status only.
        let Ok(txt) = std::fs::read_to_string(&p) else {
            continue;
        };
        let title = txt
            .lines()
            .find(|l| l.trim_start().starts_with('#'))
            .map(|l| l.trim().trim_start_matches('#').trim().to_string())
            .unwrap_or_else(|| "(untitled)".to_string());
        let status = txt
            .lines()
            .find_map(|l| l.trim_start().strip_prefix("- Status:"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "(unknown)".to_string());
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("adr");
        out.push(format!("{} — {} — {}", name, status, title));
        if out.len() >= 12 {
            break;
        }
    }
    out
}

fn tool_signatures(tools: &ToolRegistry) -> Vec<String> {
    let mut schemas = tools.get_schemas();
    schemas.sort_by(|a, b| {
        let an = a
            .get("function")
            .and_then(|f| f.get("name"))
            .and_then(|n| n.as_str())
            .unwrap_or("");
        let bn = b
            .get("function")
            .and_then(|f| f.get("name"))
            .and_then(|n| n.as_str())
            .unwrap_or("");
        an.cmp(bn)
    });

    let mut out = Vec::new();
    for s in schemas {
        let Some(func) = s.get("function") else {
            continue;
        };
        let Some(name) = func.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        let params = func
            .get("parameters")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let required: Vec<String> = params
            .get("required")
            .and_then(|r| r.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|x| x.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let mut props: Vec<String> = params
            .get("properties")
            .and_then(|p| p.as_object())
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        props.sort();
        let props_disp = if props.len() > 10 {
            format!("{}, …(+{})", props[..10].join(","), props.len() - 10)
        } else {
            props.join(",")
        };
        let required_disp = if required.is_empty() {
            "-".to_string()
        } else {
            required.join(",")
        };
        out.push(format!(
            "{} (required: {}; props: {})",
            name, required_disp, props_disp
        ));
        if out.len() >= 40 {
            break;
        }
    }
    out
}
