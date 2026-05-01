use anyhow::Result;

use super::{build_tool_registry, ratio, weighted_mean, EvalComputation};

pub(super) fn compute_eval_101_tool_call_quality() -> Result<EvalComputation> {
    #[derive(Clone)]
    struct ToolCallQualityCase {
        name: &'static str,
        calls: Vec<(String, serde_json::Value)>,
        preferred: Vec<&'static str>,
        forbidden: Vec<&'static str>,
        max_completed_tools: usize,
    }

    let registry = build_tool_registry();
    let schemas = registry.get_schemas();
    let schema_map = crate::app_core::tool_arg_emitter::schema_map_by_tool_name(&schemas);
    let cases = vec![
        ToolCallQualityCase {
            name: "single read_file call for local repo inspection",
            calls: vec![(
                "read_file".to_string(),
                serde_json::json!({ "path": "Cargo.toml" }),
            )],
            preferred: vec!["read_file"],
            forbidden: vec!["execute_command"],
            max_completed_tools: 1,
        },
        ToolCallQualityCase {
            name: "offline docs lookup prefers docs_search",
            calls: vec![(
                "docs_search".to_string(),
                serde_json::json!({ "query": "Paragraph widget", "scope": "global", "max_results": 3 }),
            )],
            preferred: vec!["docs_search"],
            forbidden: vec!["web_search", "read_url"],
            max_completed_tools: 1,
        },
        ToolCallQualityCase {
            name: "repo text search prefers grep_files",
            calls: vec![(
                "grep_files".to_string(),
                serde_json::json!({ "pattern": "VerifierCheckStarted", "path": "src" }),
            )],
            preferred: vec!["grep_files"],
            forbidden: vec!["execute_command"],
            max_completed_tools: 1,
        },
        ToolCallQualityCase {
            name: "repo mutation flows through selfmod_plan",
            calls: vec![(
                "selfmod_plan".to_string(),
                serde_json::json!({
                    "intent": { "what": "adjust function", "why": "regression fix", "risks": "low" },
                    "changes": [{
                        "path": "src/lib.rs",
                        "new_content": "pub fn placeholder() {}\n"
                    }],
                    "impact": { "max_depth": 1, "max_nodes": 8 }
                }),
            )],
            preferred: vec!["selfmod_plan"],
            forbidden: vec!["write_file", "append_file", "search_replace"],
            max_completed_tools: 1,
        },
    ];

    let mut failures = Vec::new();
    let mut cases_passed = 0usize;
    let mut preferred_matches = 0usize;
    let mut preferred_total = 0usize;
    let mut forbidden_violations = 0usize;
    let mut valid_args = 0usize;
    let mut total_calls = 0usize;
    let mut completed_sum = 0usize;

    for case in &cases {
        let mut case_failed = false;
        let names: Vec<&str> = case.calls.iter().map(|(name, _)| name.as_str()).collect();
        completed_sum += case.calls.len();
        total_calls += case.calls.len();

        for preferred in &case.preferred {
            preferred_total += 1;
            if names.iter().any(|name| name == preferred) {
                preferred_matches += 1;
            } else {
                case_failed = true;
                failures.push(format!(
                    "{}: preferred tool '{}' missing",
                    case.name, preferred
                ));
            }
        }

        for forbidden in &case.forbidden {
            if names.iter().any(|name| name == forbidden) {
                case_failed = true;
                forbidden_violations += 1;
                failures.push(format!(
                    "{}: forbidden tool '{}' was present",
                    case.name, forbidden
                ));
            }
        }

        if case.calls.len() > case.max_completed_tools {
            case_failed = true;
            failures.push(format!(
                "{}: completed {} tools (max {})",
                case.name,
                case.calls.len(),
                case.max_completed_tools
            ));
        }

        for (name, args) in &case.calls {
            let Some(schema) = schema_map.get(name) else {
                case_failed = true;
                failures.push(format!("{}: schema missing for tool '{}'", case.name, name));
                continue;
            };
            let arg_errors =
                crate::app_core::tool_arg_emitter::validate_args_basic(&schema.parameters, args);
            if arg_errors.is_empty() {
                valid_args += 1;
            } else {
                case_failed = true;
                failures.push(format!(
                    "{}: invalid args for '{}': {}",
                    case.name,
                    name,
                    arg_errors.join("; ")
                ));
            }
        }

        if !case_failed {
            cases_passed += 1;
        }
    }

    let case_pass_rate = ratio(cases_passed, cases.len());
    let preferred_tool_match_rate = ratio(preferred_matches, preferred_total);
    let arg_validation_rate = ratio(valid_args, total_calls);
    let avg_completed_tools_per_case = if cases.is_empty() {
        0.0
    } else {
        completed_sum as f64 / cases.len() as f64
    };
    let score = weighted_mean(&[
        (case_pass_rate, 0.40),
        (preferred_tool_match_rate, 0.25),
        (arg_validation_rate, 0.25),
        (if forbidden_violations == 0 { 1.0 } else { 0.0 }, 0.10),
    ]);

    Ok(EvalComputation {
        passed: failures.is_empty(),
        score,
        metrics: serde_json::json!({
            "cases_total": cases.len(),
            "cases_passed": cases_passed,
            "case_pass_rate": case_pass_rate,
            "preferred_tool_match_rate": preferred_tool_match_rate,
            "forbidden_tool_violation_count": forbidden_violations,
            "avg_completed_tools_per_case": avg_completed_tools_per_case,
            "arg_validation_rate": arg_validation_rate,
        }),
        failures,
    })
}
