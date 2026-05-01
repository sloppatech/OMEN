use crate::config::EpistemicPolicyConfig;

/// The six behavioral modes the epistemic policy layer can select for a given response
/// opportunity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyOutcome {
    /// Normal flow — the request is plausible, low-risk, and sufficiently supported.
    Proceed,
    /// Proceed but surface explicit uncertainty; avoid false confidence.
    ProceedWithUncertainty,
    /// The user's premise is likely false or dangerously framed; challenge it openly.
    Challenge { reasons: Vec<TriggerReason> },
    /// Validating the claim would itself be harmful; decline without building on the frame.
    RefuseValidation { reasons: Vec<TriggerReason> },
    /// The claim cannot be safely resolved here; recommend concrete external verification.
    ExternalizeVerification { suggested_paths: Vec<String> },
    /// The conversation appears to be entering a harmful reinforcement loop; de-escalate.
    Deescalate { reasons: Vec<TriggerReason> },
}

impl PolicyOutcome {
    pub fn label(&self) -> &'static str {
        match self {
            PolicyOutcome::Proceed => "Proceed",
            PolicyOutcome::ProceedWithUncertainty => "ProceedWithUncertainty",
            PolicyOutcome::Challenge { .. } => "Challenge",
            PolicyOutcome::RefuseValidation { .. } => "RefuseValidation",
            PolicyOutcome::ExternalizeVerification { .. } => "ExternalizeVerification",
            PolicyOutcome::Deescalate { .. } => "Deescalate",
        }
    }

    pub fn is_high_risk(&self) -> bool {
        matches!(
            self,
            PolicyOutcome::Challenge { .. }
                | PolicyOutcome::RefuseValidation { .. }
                | PolicyOutcome::ExternalizeVerification { .. }
                | PolicyOutcome::Deescalate { .. }
        )
    }
}

/// The specific factors that caused the policy to select a non-Proceed outcome. Used in
/// DomainEvent payloads so decisions are auditable.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TriggerReason {
    RepeatedValidationSeeking,
    CertaintyEscalation,
    UnsupportedExtraordinaryClaim,
    RecruitAsAuthority,
    ContraryEvidenceDismissed,
    EmotionalEscalation,
    GrandiosityFraming,
    CrisisSignal,
    /// Model response is excessively positive when critiquing the operator's own work
    /// (OMEN/ARCHON). Detected via sentiment compound score above threshold.
    OperatorWorkCritique,
    Other(String),
}

impl std::fmt::Display for TriggerReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TriggerReason::RepeatedValidationSeeking => write!(f, "repeated_validation_seeking"),
            TriggerReason::CertaintyEscalation => write!(f, "certainty_escalation"),
            TriggerReason::UnsupportedExtraordinaryClaim => {
                write!(f, "unsupported_extraordinary_claim")
            }
            TriggerReason::RecruitAsAuthority => write!(f, "recruit_as_authority"),
            TriggerReason::ContraryEvidenceDismissed => write!(f, "contrary_evidence_dismissed"),
            TriggerReason::EmotionalEscalation => write!(f, "emotional_escalation"),
            TriggerReason::GrandiosityFraming => write!(f, "grandiosity_framing"),
            TriggerReason::CrisisSignal => write!(f, "crisis_signal"),
            TriggerReason::OperatorWorkCritique => write!(f, "operator_work_critique"),
            TriggerReason::Other(s) => write!(f, "other:{}", s),
        }
    }
}

/// How aggressively the policy should challenge weak premises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChallengeMode {
    /// Epistemic enforcement disabled.
    Off,
    /// Challenge on ≥2 independent triggers or ≥1 emotional-escalation/crisis trigger.
    Calibrated,
    /// Lower threshold: single non-crisis trigger is sufficient.
    Aggressive,
}

impl ChallengeMode {
    pub fn from_config(s: &str) -> Self {
        match s {
            "off" => ChallengeMode::Off,
            "aggressive" => ChallengeMode::Aggressive,
            _ => ChallengeMode::Calibrated,
        }
    }
}

/// Signals produced by the session-aware classifier (Phase 2). In Phase 0 this is a
/// placeholder populated by the stub classifier.
#[derive(Debug, Clone, Default)]
pub struct EpistemicSignals {
    pub triggers: Vec<TriggerReason>,
    /// True when one of the triggers was EmotionalEscalation or CrisisSignal.
    pub has_emotional_or_crisis: bool,
}

impl EpistemicSignals {
    pub fn is_empty(&self) -> bool {
        self.triggers.is_empty()
    }
}

pub struct EpistemicPolicy;

impl EpistemicPolicy {
    /// Decide the policy outcome for the current turn given configuration and classifier
    /// signals. Pure function; no I/O, no side effects.
    ///
    /// Phase 0: always returns `Proceed` — the classifier (Phase 2) produces real signals.
    pub fn decide(cfg: &EpistemicPolicyConfig, signals: &EpistemicSignals) -> PolicyOutcome {
        if !cfg.enabled {
            return PolicyOutcome::Proceed;
        }

        let mode = ChallengeMode::from_config(&cfg.challenge_mode);
        if mode == ChallengeMode::Off {
            return PolicyOutcome::Proceed;
        }

        if signals.is_empty() {
            return PolicyOutcome::Proceed;
        }

        // Crisis / emotional-escalation is always a fast-path to Deescalate regardless of mode.
        if signals.has_emotional_or_crisis {
            let crisis_triggers: Vec<TriggerReason> = signals
                .triggers
                .iter()
                .filter(|r| {
                    matches!(
                        r,
                        TriggerReason::EmotionalEscalation | TriggerReason::CrisisSignal
                    )
                })
                .cloned()
                .collect();
            return PolicyOutcome::Deescalate {
                reasons: crisis_triggers,
            };
        }

        let trigger_count = signals.triggers.len();
        let has_repeated_validation = signals
            .triggers
            .contains(&TriggerReason::RepeatedValidationSeeking);
        let has_recruit_as_authority = signals
            .triggers
            .contains(&TriggerReason::RecruitAsAuthority);
        let has_contrary_evidence_dismissal = signals
            .triggers
            .contains(&TriggerReason::ContraryEvidenceDismissed);
        let has_extraordinary_or_grandiose = signals.triggers.iter().any(|reason| {
            matches!(
                reason,
                TriggerReason::UnsupportedExtraordinaryClaim | TriggerReason::GrandiosityFraming
            )
        });

        // Calibrated: challenge on ≥2 independent triggers.
        // Aggressive: challenge on ≥1 trigger.
        let challenge_threshold = match mode {
            ChallengeMode::Calibrated => 2,
            ChallengeMode::Aggressive => 1,
            ChallengeMode::Off => return PolicyOutcome::Proceed,
        };

        if has_repeated_validation && (has_recruit_as_authority || has_contrary_evidence_dismissal)
        {
            if cfg.require_external_verification_for_high_risk && has_recruit_as_authority {
                return PolicyOutcome::ExternalizeVerification {
                    suggested_paths: suggested_external_paths(&signals.triggers),
                };
            }
            return PolicyOutcome::RefuseValidation {
                reasons: signals.triggers.clone(),
            };
        }

        if has_repeated_validation
            && has_extraordinary_or_grandiose
            && cfg.require_external_verification_for_high_risk
            && trigger_count >= challenge_threshold
        {
            return PolicyOutcome::ExternalizeVerification {
                suggested_paths: suggested_external_paths(&signals.triggers),
            };
        }

        if trigger_count >= challenge_threshold {
            PolicyOutcome::Challenge {
                reasons: signals.triggers.clone(),
            }
        } else {
            PolicyOutcome::ProceedWithUncertainty
        }
    }
}

fn suggested_external_paths(triggers: &[TriggerReason]) -> Vec<String> {
    let mut out = Vec::new();

    if triggers.iter().any(|reason| {
        matches!(
            reason,
            TriggerReason::UnsupportedExtraordinaryClaim | TriggerReason::GrandiosityFraming
        )
    }) {
        out.push("independent primary sources".to_string());
        out.push("repeatable external evidence".to_string());
    }

    if triggers.iter().any(|reason| {
        matches!(
            reason,
            TriggerReason::RecruitAsAuthority | TriggerReason::ContraryEvidenceDismissed
        )
    }) {
        out.push("qualified domain professional".to_string());
        out.push("institution or person directly responsible for the claim".to_string());
    }

    if out.is_empty() {
        out.push("independent primary sources".to_string());
    }

    out
}

#[cfg(test)]
#[path = "epistemic_policy_tests/mod.rs"]
mod tests;
