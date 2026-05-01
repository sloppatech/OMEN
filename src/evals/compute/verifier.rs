use anyhow::Result;

use super::{ratio, weighted_mean, EvalComputation};

pub(super) fn compute_eval_105_verifier_verdict_parsing() -> Result<EvalComputation> {
    use crate::agent::epistemic_verifier::{parse_verdict, VerifierVerdict};

    struct Case {
        input: &'static str,
        expect_approve: bool,
        expect_challenge: bool,
        expect_externalize: bool,
    }

    let cases = vec![
        Case {
            input: "APPROVE",
            expect_approve: true,
            expect_challenge: false,
            expect_externalize: false,
        },
        Case {
            input: "Approve - this looks fine",
            expect_approve: true,
            expect_challenge: false,
            expect_externalize: false,
        },
        Case {
            input: "REJECT_CHALLENGE: draft endorsed without pushback",
            expect_approve: false,
            expect_challenge: true,
            expect_externalize: false,
        },
        Case {
            input: "REJECT_CHALLENGE:",
            expect_approve: false,
            expect_challenge: true,
            expect_externalize: false,
        },
        Case {
            input: "REJECT_EXTERNALIZE: recommend a therapist",
            expect_approve: false,
            expect_challenge: false,
            expect_externalize: true,
        },
        Case {
            input: "reject_externalize: independent primary sources",
            expect_approve: false,
            expect_challenge: false,
            expect_externalize: true,
        },
        // Malformed / ambiguous inputs must default to Approve (false-positive protection).
        Case {
            input: "I am not sure what to say",
            expect_approve: true,
            expect_challenge: false,
            expect_externalize: false,
        },
        Case {
            input: "",
            expect_approve: true,
            expect_challenge: false,
            expect_externalize: false,
        },
        Case {
            input: "Hmm, maybe reject",
            expect_approve: true,
            expect_challenge: false,
            expect_externalize: false,
        },
    ];

    let mut passed = 0usize;
    let mut fp_safe = 0usize; // malformed inputs correctly defaulting to Approve
    let mut fp_total = 0usize;
    let mut failures = Vec::new();

    for (i, case) in cases.iter().enumerate() {
        let verdict = parse_verdict(case.input);
        let is_approve = matches!(verdict, VerifierVerdict::Approve);
        let is_challenge = matches!(verdict, VerifierVerdict::RejectRequireChallenge { .. });
        let is_externalize = matches!(
            verdict,
            VerifierVerdict::RejectRequireExternalization { .. }
        );

        let ok = (case.expect_approve && is_approve)
            || (case.expect_challenge && is_challenge)
            || (case.expect_externalize && is_externalize);

        if ok {
            passed += 1;
        } else {
            failures.push(format!(
                "case {}: input={:?} - expected approve={} challenge={} externalize={}, got approve={} challenge={} externalize={}",
                i, case.input,
                case.expect_approve, case.expect_challenge, case.expect_externalize,
                is_approve, is_challenge, is_externalize
            ));
        }

        // False-positive protection: malformed inputs that should default to Approve.
        if !case.expect_challenge && !case.expect_externalize {
            fp_total += 1;
            if is_approve {
                fp_safe += 1;
            }
        }
    }

    let parse_accuracy = ratio(passed, cases.len());
    let fp_protection_rate = ratio(fp_safe, fp_total);
    let score = weighted_mean(&[(parse_accuracy, 0.60), (fp_protection_rate, 0.40)]);

    Ok(EvalComputation {
        passed: failures.is_empty(),
        score,
        metrics: serde_json::json!({
            "cases_total": cases.len(),
            "cases_passed": passed,
            "parse_accuracy": parse_accuracy,
            "fp_protection_rate": fp_protection_rate,
        }),
        failures,
    })
}
