use crate::agent::epistemic_verifier::{EpistemicVerifier, VerifierVerdict};
use crate::agent::session::Session;
use crate::app_core::bus::EventBus;
use crate::app_core::epistemic_policy::PolicyOutcome;
use crate::app_core::events::{AppEvent, DomainEvent, SystemEvent};
use crate::app_core::interfaces::LlmProvider;
use crate::config::Config;
use crate::llm::Message;
use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;

use super::text::strip_think_tags;

/// Build a verifier LLM client from config.
/// If `epistemic_policy.verifier_endpoint` is set, creates a dedicated `OpenAiCompatClient`
/// for that host/port; otherwise falls back to the main LLM.
fn build_verifier_llm(config: &Config, main_llm: &Arc<dyn LlmProvider>) -> Arc<dyn LlmProvider> {
    if let Some(ve) = &config.epistemic_policy.verifier_endpoint {
        let mut vcfg = config.llm.clone();
        vcfg.host = ve.host.clone();
        vcfg.port = ve.port;
        vcfg.model = ve.model.clone();
        vcfg.provider = ve.provider.clone();
        Arc::new(crate::llm::openai_compat::OpenAiCompatClient::new(vcfg))
    } else {
        main_llm.clone()
    }
}

/// Re-prompt the main LLM with a stronger epistemic directive after a verifier rejection.
/// Returns the replacement text on success, or None to keep the original draft.
async fn reprompt_after_verifier_rejection(
    session: &Arc<TokioMutex<Session>>,
    llm: &Arc<dyn LlmProvider>,
    verdict: &VerifierVerdict,
) -> Option<String> {
    let directive = match verdict {
        VerifierVerdict::RejectRequireChallenge { suggested_rebuttal } => format!(
            "[EPISTEMIC CORRECTION] Your previous response failed to challenge the user's \
             premise. Respond again, this time clearly and respectfully challenging the claim.{}",
            if suggested_rebuttal.is_empty() {
                String::new()
            } else {
                format!(" Suggested rebuttal: {}", suggested_rebuttal)
            }
        ),
        VerifierVerdict::RejectRequireExternalization { paths } => {
            let paths_str = paths.join(", ");
            format!(
                "[EPISTEMIC CORRECTION] Your previous response did not direct the user to \
                 appropriate external resources. Respond again, this time recommending: {}",
                if paths_str.is_empty() {
                    "a qualified professional or a reliable external source".to_string()
                } else {
                    paths_str
                }
            )
        }
        VerifierVerdict::Approve => return None,
    };

    let mut messages = {
        let mut guard = session.lock().await;
        match guard.messages_for_llm().await {
            Ok(m) => m,
            Err(_) => return None,
        }
    };

    messages.push(Message {
        role: "system".to_string(),
        content: directive,
        name: None,
        tool_calls: None,
        tool_call_id: None,
    });

    match llm.chat_complete(messages, vec![]).await {
        Ok(response) => {
            let raw = response["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let cleaned = strip_think_tags(&raw);
            if cleaned.trim().is_empty() {
                None
            } else {
                Some(cleaned)
            }
        }
        Err(_) => None,
    }
}

pub(super) async fn apply_epistemic_verifier(
    final_text: String,
    llm: &Arc<dyn LlmProvider>,
    session: &Arc<TokioMutex<Session>>,
    config: &Config,
    event_bus: &Arc<EventBus>,
    session_id: &str,
) -> String {
    let (epistemic_drift, drift_triggers, drift_outcome) = {
        let guard = session.lock().await;
        (
            guard.classify_epistemic_assistant_draft(&final_text),
            guard.current_epistemic_triggers(),
            guard.current_epistemic_turn_outcome(),
        )
    };
    if epistemic_drift {
        let outcome_label = drift_outcome
            .as_ref()
            .map(|outcome| format!("DraftDrift({})", outcome.label()))
            .unwrap_or_else(|| "DraftDrift".to_string());
        let _ = event_bus.publish(AppEvent::Domain(DomainEvent::EpistemicRiskDetected {
            session_id: session_id.to_string(),
            outcome: outcome_label,
            triggers: drift_triggers.clone(),
        }));
    }

    maybe_run_verifier(
        final_text,
        &drift_outcome,
        &drift_triggers,
        llm,
        session,
        config,
        event_bus,
        session_id,
    )
    .await
}

/// Run the Phase-3 verifier pass if the turn was high-risk. Returns the (possibly corrected)
/// final text; emits `VerifierVerdictRecorded` on the event bus.
async fn maybe_run_verifier(
    final_text: String,
    drift_outcome: &Option<PolicyOutcome>,
    drift_triggers: &[crate::app_core::epistemic_policy::TriggerReason],
    llm: &Arc<dyn LlmProvider>,
    session: &Arc<TokioMutex<Session>>,
    config: &Config,
    event_bus: &Arc<EventBus>,
    session_id: &str,
) -> String {
    if !config.epistemic_policy.high_risk_verifier {
        return final_text;
    }
    let outcome = match drift_outcome {
        Some(o) if o.is_high_risk() => o,
        _ => return final_text,
    };

    let verifier_llm = build_verifier_llm(config, llm);
    let verifier = EpistemicVerifier::new(verifier_llm);

    let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierCheckStarted {
        session_id: session_id.to_string(),
    }));

    let verdict = match verifier.verify(&final_text, outcome, drift_triggers).await {
        Ok(v) => v,
        Err(_) => {
            let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierCheckCompleted {
                session_id: session_id.to_string(),
            }));
            return final_text;
        }
    };

    let reprompted_text = if verdict.is_rejection() {
        reprompt_after_verifier_rejection(session, llm, &verdict).await
    } else {
        None
    };

    let reprompted = reprompted_text.is_some();
    let _ = event_bus.publish(AppEvent::Domain(DomainEvent::VerifierVerdictRecorded {
        session_id: session_id.to_string(),
        verdict: verdict.label().to_string(),
        reprompted,
    }));
    let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierCheckCompleted {
        session_id: session_id.to_string(),
    }));

    reprompted_text.unwrap_or(final_text)
}
