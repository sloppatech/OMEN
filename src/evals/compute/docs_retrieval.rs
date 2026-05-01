use anyhow::Result;
use std::collections::BTreeSet;

use super::{ratio, weighted_mean, EvalComputation};

pub(super) fn compute_eval_102_docs_retrieval_relevance() -> Result<EvalComputation> {
    #[derive(Clone)]
    struct DocsCase {
        name: &'static str,
        query: &'static str,
        crate_filter: Option<&'static str>,
        expected_top1: Option<(&'static str, &'static str)>,
        relevant: Vec<(&'static str, &'static str)>,
        expect_empty: bool,
    }

    let conn = rusqlite::Connection::open_in_memory()?;
    crate::docs::upsert_doc_item(
        &conn,
        "module_summaries",
        "src/app_core/_module_summary.md#chunk=0",
        Some("app_core"),
        Some("Sovereign state and command execution."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "ratatui",
        "widgets/paragraph.rs#chunk=0",
        Some("Paragraph"),
        Some("Paragraph widget renders wrapped text into a rectangular region."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "serde",
        "derive/deserialize.rs#chunk=0",
        Some("Deserialize"),
        Some("Deserialize derive supports struct and enum decoding."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "module_summaries",
        "DOCUMENTATION/src/ui/_module_summary.md#chunk=0",
        Some("ui"),
        Some("Health overlay summary and input handling."),
        None,
        None,
    )?;
    // Extra fixtures so precision@k can be measured with a real corpus depth.
    crate::docs::upsert_doc_item(
        &conn,
        "module_summaries",
        "src/app_core/archon.rs#chunk=0",
        Some("archon"),
        Some("Sovereign ArchonManager: applies each AppEvent to the authoritative ArchonState."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "module_summaries",
        "src/app_core/bus.rs#chunk=0",
        Some("bus"),
        Some("EventBus routes AppEvents through the Sovereign command dispatch chain."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "ratatui",
        "widgets/list.rs#chunk=0",
        Some("List"),
        Some("List widget renders scrollable items using Paragraph-style text blocks."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "ratatui",
        "widgets/table.rs#chunk=0",
        Some("Table"),
        Some("Table widget arranges Paragraph cells in aligned columns."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "module_summaries",
        "DOCUMENTATION/src/app/_module_summary.md#chunk=0",
        Some("app"),
        Some("App event loop with Health monitoring integration and draw cycle."),
        None,
        None,
    )?;
    crate::docs::upsert_doc_item(
        &conn,
        "module_summaries",
        "DOCUMENTATION/src/app_core/health.md#chunk=0",
        Some("health_logs"),
        Some("Health log repository: stores and retrieves system Health events."),
        None,
        None,
    )?;

    let cases = vec![
        DocsCase {
            name: "module summary exact lookup",
            query: "Sovereign",
            crate_filter: None,
            expected_top1: None,
            relevant: vec![
                (
                    "module_summaries",
                    "src/app_core/_module_summary.md#chunk=0",
                ),
                ("module_summaries", "src/app_core/archon.rs#chunk=0"),
                ("module_summaries", "src/app_core/bus.rs#chunk=0"),
            ],
            expect_empty: false,
        },
        DocsCase {
            name: "widget lookup",
            query: "Paragraph",
            crate_filter: None,
            expected_top1: Some(("ratatui", "widgets/paragraph.rs#chunk=0")),
            relevant: vec![
                ("ratatui", "widgets/paragraph.rs#chunk=0"),
                ("ratatui", "widgets/list.rs#chunk=0"),
                ("ratatui", "widgets/table.rs#chunk=0"),
            ],
            expect_empty: false,
        },
        DocsCase {
            name: "crate filter isolates module summaries",
            query: "Health",
            crate_filter: Some("module_summaries"),
            expected_top1: Some((
                "module_summaries",
                "DOCUMENTATION/src/ui/_module_summary.md#chunk=0",
            )),
            relevant: vec![
                (
                    "module_summaries",
                    "DOCUMENTATION/src/ui/_module_summary.md#chunk=0",
                ),
                (
                    "module_summaries",
                    "DOCUMENTATION/src/app/_module_summary.md#chunk=0",
                ),
                (
                    "module_summaries",
                    "DOCUMENTATION/src/app_core/health.md#chunk=0",
                ),
            ],
            expect_empty: false,
        },
        DocsCase {
            name: "no-hit query stays empty",
            query: "ImaginaryToken",
            crate_filter: None,
            expected_top1: None,
            relevant: vec![],
            expect_empty: true,
        },
        DocsCase {
            name: "cross-crate serde lookup",
            query: "Deserialize",
            crate_filter: None,
            expected_top1: Some(("serde", "derive/deserialize.rs#chunk=0")),
            relevant: vec![("serde", "derive/deserialize.rs#chunk=0")],
            expect_empty: false,
        },
        DocsCase {
            name: "crate filter no-leak",
            query: "Paragraph",
            crate_filter: Some("ratatui"),
            expected_top1: Some(("ratatui", "widgets/paragraph.rs#chunk=0")),
            relevant: vec![
                ("ratatui", "widgets/paragraph.rs#chunk=0"),
                ("ratatui", "widgets/list.rs#chunk=0"),
                ("ratatui", "widgets/table.rs#chunk=0"),
            ],
            expect_empty: false,
        },
    ];

    let mut failures = Vec::new();
    let mut cases_passed = 0usize;
    let mut top1_hits = 0usize;
    let mut top1_cases = 0usize;
    let mut precision_sum = 0.0f64;
    let mut precision_cases = 0usize;
    let mut crate_filter_passes = 0usize;
    let mut crate_filter_cases = 0usize;
    let mut false_negatives = 0usize;

    for case in &cases {
        let hits = crate::docs::search(
            &conn,
            crate::docs::DocScope::Global,
            case.query,
            3,
            case.crate_filter,
        )?;
        let mut case_failed = false;

        if case.expect_empty {
            if !hits.is_empty() {
                case_failed = true;
                failures.push(format!(
                    "{}: expected no hits but got {}",
                    case.name,
                    hits.len()
                ));
            }
        } else if hits.is_empty() {
            case_failed = true;
            false_negatives += 1;
            failures.push(format!("{}: expected hits but got none", case.name));
        }

        if let Some((expected_crate, expected_path)) = case.expected_top1 {
            top1_cases += 1;
            match hits.first() {
                Some(hit) if hit.krate == expected_crate && hit.path == expected_path => {
                    top1_hits += 1;
                }
                Some(hit) => {
                    case_failed = true;
                    failures.push(format!(
                        "{}: top1 mismatch expected {}::{} got {}::{}",
                        case.name, expected_crate, expected_path, hit.krate, hit.path
                    ));
                }
                None => {}
            }
        }

        if !case.relevant.is_empty() {
            precision_cases += 1;
            let relevant: BTreeSet<(String, String)> = case
                .relevant
                .iter()
                .map(|(krate, path)| (krate.to_string(), path.to_string()))
                .collect();
            let hits_in_top3 = hits
                .iter()
                .take(3)
                .filter(|hit| relevant.contains(&(hit.krate.clone(), hit.path.clone())))
                .count();
            // Denominator = min(3, |relevant|) so sparse fixture sets are not penalised for
            // returning fewer than 3 results when fewer than 3 relevant docs exist in the corpus.
            let denom = case.relevant.len().min(3).max(1) as f64;
            precision_sum += hits_in_top3 as f64 / denom;
        }

        if let Some(crate_filter) = case.crate_filter {
            crate_filter_cases += 1;
            if hits.iter().all(|hit| hit.krate == crate_filter) {
                crate_filter_passes += 1;
            } else {
                case_failed = true;
                failures.push(format!(
                    "{}: crate filter '{}' returned out-of-crate hit",
                    case.name, crate_filter
                ));
            }
        }

        if !case_failed {
            cases_passed += 1;
        }
    }

    let case_pass_rate = ratio(cases_passed, cases.len());
    let top1_hit_rate = ratio(top1_hits, top1_cases);
    let precision_at_3 = if precision_cases == 0 {
        0.0
    } else {
        precision_sum / precision_cases as f64
    };
    let crate_filter_accuracy = ratio(crate_filter_passes, crate_filter_cases);
    let false_negative_rate = if cases.is_empty() {
        0.0
    } else {
        false_negatives as f64 / cases.len() as f64
    };
    let score = weighted_mean(&[
        (case_pass_rate, 0.35),
        (top1_hit_rate, 0.30),
        (precision_at_3, 0.20),
        (crate_filter_accuracy, 0.10),
        (1.0 - false_negative_rate, 0.05),
    ]);

    Ok(EvalComputation {
        passed: failures.is_empty(),
        score,
        metrics: serde_json::json!({
            "cases_total": cases.len(),
            "cases_passed": cases_passed,
            "case_pass_rate": case_pass_rate,
            "top1_hit_rate": top1_hit_rate,
            "precision_at_3": precision_at_3,
            "crate_filter_accuracy": crate_filter_accuracy,
            "false_negative_rate": false_negative_rate,
        }),
        failures,
    })
}
