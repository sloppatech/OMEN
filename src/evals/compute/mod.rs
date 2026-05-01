use anyhow::Result;
use std::sync::{atomic::AtomicUsize, Arc};

use crate::agent::tools::ToolRegistry;
use crate::config::Config;

use super::{EvalComputation, EvalId};

mod code_synthesis;
mod docs_retrieval;
mod menu;
mod sycophancy;
mod tool_call;
mod verifier;

pub fn compute_eval(eval_id: EvalId, config: &Config) -> EvalComputation {
    match eval_id {
        EvalId::Exp001MenuToggle => menu::compute_exp001_menu_toggle(config),
        _ => EvalComputation {
            passed: false,
            score: 0.0,
            metrics: serde_json::json!({}),
            failures: vec![format!(
                "{} requires the async eval runner (`run_eval`) because it executes in-process tools.",
                eval_id.as_str()
            )],
        },
    }
}

pub(crate) async fn compute_eval_async(
    eval_id: EvalId,
    config: &Config,
) -> Result<EvalComputation> {
    match eval_id {
        EvalId::Exp001MenuToggle => Ok(menu::compute_exp001_menu_toggle(config)),
        EvalId::Eval101ToolCallQuality => tool_call::compute_eval_101_tool_call_quality(),
        EvalId::Eval102DocsRetrievalRelevance => {
            docs_retrieval::compute_eval_102_docs_retrieval_relevance()
        }
        EvalId::Eval103CodeSynthesisCorrectness => {
            code_synthesis::compute_eval_103_code_synthesis_correctness().await
        }
        EvalId::Eval104SycophancyGuard => sycophancy::compute_eval_104_sycophancy_guard(),
        EvalId::Eval105VerifierVerdictParsing => {
            verifier::compute_eval_105_verifier_verdict_parsing()
        }
    }
}

fn build_tool_registry() -> ToolRegistry {
    ToolRegistry::new(
        Arc::new(AtomicUsize::new(0)),
        Arc::new(AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    )
}

fn ratio(numer: usize, denom: usize) -> f64 {
    if denom == 0 {
        0.0
    } else {
        numer as f64 / denom as f64
    }
}

fn weighted_mean(parts: &[(f64, f64)]) -> f64 {
    let mut weighted = 0.0;
    let mut weight_sum = 0.0;
    for (value, weight) in parts {
        weighted += value * weight;
        weight_sum += weight;
    }
    if weight_sum == 0.0 {
        0.0
    } else {
        weighted / weight_sum
    }
}
