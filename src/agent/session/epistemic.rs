use super::Session;
use crate::agent::epistemic_classifier::{
    render_turn_directive, EpistemicClassifier, HeuristicClassifier,
};
use crate::app_core::context_artifacts::{
    ArtifactKind, ArtifactPriority, CompressionMode, ContextArtifact,
};
use crate::app_core::epistemic_policy::{EpistemicPolicy, EpistemicSignals, PolicyOutcome};
use crate::llm::Message;

impl Session {
    pub fn classify_epistemic_user_turn(
        &mut self,
        user_input: &str,
    ) -> (EpistemicSignals, PolicyOutcome) {
        let classifier = HeuristicClassifier;
        let signals = classifier.classify_user_turn(user_input, &self.epistemic_session_state);
        let outcome = EpistemicPolicy::decide(&self.epistemic_policy_config, &signals);
        self.epistemic_session_state.record_user_turn(
            user_input,
            &signals,
            &outcome,
            &self.epistemic_policy_config,
        );

        let turn_outcome = match &outcome {
            PolicyOutcome::Proceed => None,
            other => Some(other.clone()),
        };
        self.set_epistemic_turn_policy(turn_outcome);
        (signals, outcome)
    }

    pub fn classify_epistemic_assistant_draft(&self, draft: &str) -> bool {
        let owc_active = self
            .epistemic_session_state
            .last_triggers
            .contains(&crate::app_core::epistemic_policy::TriggerReason::OperatorWorkCritique);

        let Some(outcome) = self.epistemic_turn_outcome.as_ref() else {
            return false;
        };
        // Skip the high-risk gate when OWC is active: positive-sycophancy maps to
        // ProceedWithUncertainty (not high-risk) but still requires a sentiment check.
        if !outcome.is_high_risk() && !owc_active {
            return false;
        }

        let classifier = HeuristicClassifier;
        classifier
            .classify_assistant_draft(draft, outcome, &self.epistemic_session_state)
            .policy_drift
    }

    pub fn current_epistemic_turn_outcome(&self) -> Option<PolicyOutcome> {
        self.epistemic_turn_outcome.clone()
    }

    pub fn current_epistemic_triggers(
        &self,
    ) -> Vec<crate::app_core::epistemic_policy::TriggerReason> {
        self.epistemic_session_state.last_triggers.clone()
    }

    pub(super) fn set_epistemic_turn_policy(&mut self, outcome: Option<PolicyOutcome>) {
        self.history
            .retain(|m| !(m.role == "system" && m.content.starts_with("[EPISTEMIC_POLICY]")));
        self.active_artifacts
            .retain(|a| a.kind != ArtifactKind::EpistemicPolicy);

        self.epistemic_turn_outcome = outcome.clone();
        let Some(outcome) = outcome else { return };
        let Some(content) = render_turn_directive(&outcome) else {
            return;
        };

        self.active_artifacts.push(
            ContextArtifact::new(
                ArtifactKind::EpistemicPolicy,
                "epistemic_policy",
                &content,
                CompressionMode::Raw,
                ArtifactPriority::Critical,
            )
            .with_provenance("set_epistemic_turn_policy"),
        );

        let msg = Message {
            role: "system".into(),
            content,
            tool_calls: None,
            tool_call_id: None,
            name: None,
        };

        if self.history.is_empty() {
            self.history.push(msg);
        } else if self.history.len() == 1 {
            self.history.push(msg);
        } else {
            let insert_at = self
                .history
                .iter()
                .enumerate()
                .skip(1)
                .take_while(|(_, m)| m.role == "system" && m.content.starts_with("[ROUTER]"))
                .map(|(i, _)| i + 1)
                .last()
                .unwrap_or(1)
                .min(self.history.len());
            self.history.insert(insert_at, msg);
        }
        self.cap_history();
    }
}
