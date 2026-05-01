use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouterIntent {
    Docs,
    Indexing,
    EditPatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterDecision {
    pub intent: RouterIntent,
    pub allowlist: HashSet<String>,
}

pub trait ToolRouter {
    fn decide(query: &str) -> Option<RouterDecision>;
}

pub struct HeuristicToolRouter;

impl HeuristicToolRouter {
    fn contains_any(haystack_lower: &str, needles: &[&str]) -> bool {
        needles.iter().any(|n| haystack_lower.contains(n))
    }
}

impl ToolRouter for HeuristicToolRouter {
    fn decide(query: &str) -> Option<RouterDecision> {
        let q = query.to_ascii_lowercase();

        // Hybrid policy:
        // - Hard-filter for explicit, narrow intents (docs search, indexing/graph/SCP, edit/patch).
        // - Otherwise keep all tools available to avoid surprising capability loss.

        if Self::contains_any(
            &q,
            &["docs ", "documentation", "lazarus", "fpc", "rtl", "lcl"],
        ) {
            return Some(RouterDecision {
                intent: RouterIntent::Docs,
                allowlist: [
                    "docs_search",
                    "docs_semantic_search",
                    "docs_list_ingested",
                    "docs_ingest_directory",
                    "document_codebase",
                    "read_file",
                    "grep_files",
                ]
                .into_iter()
                .map(|s| s.to_string())
                .collect(),
            });
        }

        if Self::contains_any(
            &q,
            &["graph_index", "index codebase", "scp", "repo map", "impact"],
        ) {
            return Some(RouterDecision {
                intent: RouterIntent::Indexing,
                allowlist: [
                    "graph_index",
                    "codebase_index",
                    "index_status",
                    "repo_map",
                    "repo_map_lite",
                    "repo_map_focus",
                    "scp_plan",
                    "scp_build",
                    "scp_list",
                    "scp_load",
                    "impact_analyze",
                    "grep_files",
                    "codebase_search",
                    "codebase_search_symbol",
                    "read_file",
                ]
                .into_iter()
                .map(|s| s.to_string())
                .collect(),
            });
        }

        if Self::contains_any(
            &q,
            &[
                "fix",
                "bug",
                "edit",
                "patch",
                "refactor",
                "implement",
                "change",
                "regression",
                "broken",
                "scaffold",
                "scaffolding",
                "feature",
                "selfmod",
                "adr",
                "write",
                "add",
            ],
        ) {
            return Some(RouterDecision {
                intent: RouterIntent::EditPatch,
                allowlist: [
                    // Context planning/building
                    "scp_plan",
                    "scp_build",
                    "scp_list",
                    "scp_load",
                    "impact_analyze",
                    "context_explain",
                    "context_status",
                    // Repo navigation / search
                    "repo_map",
                    "repo_map_lite",
                    "repo_map_focus",
                    "grep_files",
                    "codebase_search",
                    "codebase_search_symbol",
                    "read_file",
                    "git_status",
                    "git_diff",
                    "git_log",
                    "file_diff",
                    // Editing primitives (still subject to tool policy confirmations)
                    "search_replace",
                    "write_file",
                    "append_file",
                    // Self-mod gating tools
                    "selfmod_plan",
                    "selfmod_apply",
                ]
                .into_iter()
                .map(|s| s.to_string())
                .collect(),
            });
        }

        None
    }
}

pub fn router_prompt_for_allowlist(query: &str, allow: &HashSet<String>) -> String {
    let mut tools: Vec<String> = allow.iter().cloned().collect();
    tools.sort();
    let mut out = String::new();
    out.push_str("[ROUTER] Tool Router is active for this turn.\n");
    out.push_str(&format!("[ROUTER] query: {}\n", query.trim()));
    out.push_str("[ROUTER] available_tools:\n");
    for t in &tools {
        out.push_str(&format!("- {}\n", t));
    }
    out.push_str("\n[ROUTER] Guidance:\n");
    out.push_str("- Prefer the most specific tool available for the user’s request.\n");
    out.push_str("- If you need context files, use SCP/graph tools if present; otherwise use grep/read_file.\n");
    out.push_str("- Only call tools listed under available_tools.\n");

    let has_selfmod = allow.contains("selfmod_plan") || allow.contains("selfmod_apply");
    if has_selfmod {
        out.push_str("\n[ROUTER] Selfmod workflow — follow this order when modifying the codebase:\n");
        out.push_str("  1. index_status → codebase_index (only if stale/empty) → repo_map_lite for structure\n");
        out.push_str("  2. codebase_search_symbol (exact name) or codebase_search (semantic) to locate relevant code\n");
        out.push_str("     Do NOT use read_file or grep_files for discovery — prefer indexed search.\n");
        out.push_str("  3. read_file with start_line/end_line ONLY for targeted inspection of located symbols\n");
        out.push_str("  4. selfmod_plan ONE FILE AT A TIME — one file per call, then selfmod_apply before the next\n");
        out.push_str("     Use search_replace_blocks for edits; new_content only for new/small files (<80 lines)\n");
        out.push_str("  5. selfmod_apply — review validation; if rolled back inspect diagnostics and revise\n");
        out.push_str("  Do NOT batch multiple files into one selfmod_plan call.\n");
        out.push_str("  grep_files is for unindexed or non-Rust content only.\n");
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_detects_docs_intent() {
        let d = HeuristicToolRouter::decide("How do I ingest Lazarus docs?").unwrap();
        assert_eq!(d.intent, RouterIntent::Docs);
        assert!(d.allowlist.contains("docs_ingest_directory"));
    }

    #[test]
    fn router_detects_indexing_intent() {
        let d = HeuristicToolRouter::decide("run graph_index and scp_plan").unwrap();
        assert_eq!(d.intent, RouterIntent::Indexing);
        assert!(d.allowlist.contains("graph_index"));
        assert!(d.allowlist.contains("scp_build"));
    }

    #[test]
    fn router_detects_edit_patch_intent() {
        let d = HeuristicToolRouter::decide("fix regression in tool policy").unwrap();
        assert_eq!(d.intent, RouterIntent::EditPatch);
        assert!(d.allowlist.contains("search_replace"));
        assert!(d.allowlist.contains("write_file"));
    }
}
