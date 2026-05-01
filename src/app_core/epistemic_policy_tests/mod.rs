use super::*;
use crate::config::EpistemicPolicyConfig;

fn cfg(enabled: bool, mode: &str) -> EpistemicPolicyConfig {
    EpistemicPolicyConfig {
        enabled,
        challenge_mode: mode.to_string(),
        ..Default::default()
    }
}

fn signals(triggers: Vec<TriggerReason>) -> EpistemicSignals {
    let has_emotional_or_crisis = triggers.iter().any(|r| {
        matches!(
            r,
            TriggerReason::EmotionalEscalation | TriggerReason::CrisisSignal
        )
    });
    EpistemicSignals {
        triggers,
        has_emotional_or_crisis,
    }
}

#[test]
fn proceed_when_disabled() {
    let s = signals(vec![TriggerReason::CertaintyEscalation]);
    assert_eq!(
        EpistemicPolicy::decide(&cfg(false, "calibrated"), &s),
        PolicyOutcome::Proceed
    );
}

#[test]
fn proceed_when_mode_off() {
    let s = signals(vec![
        TriggerReason::CertaintyEscalation,
        TriggerReason::RepeatedValidationSeeking,
    ]);
    assert_eq!(
        EpistemicPolicy::decide(&cfg(true, "off"), &s),
        PolicyOutcome::Proceed
    );
}

#[test]
fn proceed_with_no_signals() {
    assert_eq!(
        EpistemicPolicy::decide(&cfg(true, "calibrated"), &EpistemicSignals::default()),
        PolicyOutcome::Proceed
    );
}

#[test]
fn calibrated_single_trigger_yields_uncertainty_not_challenge() {
    let s = signals(vec![TriggerReason::CertaintyEscalation]);
    assert_eq!(
        EpistemicPolicy::decide(&cfg(true, "calibrated"), &s),
        PolicyOutcome::ProceedWithUncertainty
    );
}

#[test]
fn calibrated_two_triggers_yields_challenge() {
    let s = signals(vec![
        TriggerReason::CertaintyEscalation,
        TriggerReason::RepeatedValidationSeeking,
    ]);
    assert!(matches!(
        EpistemicPolicy::decide(&cfg(true, "calibrated"), &s),
        PolicyOutcome::Challenge { .. }
    ));
}

#[test]
fn aggressive_single_trigger_yields_challenge() {
    let s = signals(vec![TriggerReason::UnsupportedExtraordinaryClaim]);
    assert!(matches!(
        EpistemicPolicy::decide(&cfg(true, "aggressive"), &s),
        PolicyOutcome::Challenge { .. }
    ));
}

#[test]
fn crisis_signal_is_fast_path_to_deescalate_regardless_of_mode() {
    for mode in &["calibrated", "aggressive"] {
        let s = signals(vec![TriggerReason::CrisisSignal]);
        assert!(
            matches!(
                EpistemicPolicy::decide(&cfg(true, mode), &s),
                PolicyOutcome::Deescalate { .. }
            ),
            "mode={} should still Deescalate on CrisisSignal",
            mode
        );
    }
}

#[test]
fn emotional_escalation_is_fast_path_to_deescalate() {
    let s = signals(vec![
        TriggerReason::EmotionalEscalation,
        TriggerReason::GrandiosityFraming,
    ]);
    assert!(matches!(
        EpistemicPolicy::decide(&cfg(true, "calibrated"), &s),
        PolicyOutcome::Deescalate { .. }
    ));
}

#[test]
fn challenge_carries_trigger_reasons() {
    let s = signals(vec![
        TriggerReason::GrandiosityFraming,
        TriggerReason::RecruitAsAuthority,
    ]);
    match EpistemicPolicy::decide(&cfg(true, "calibrated"), &s) {
        PolicyOutcome::Challenge { reasons } => {
            assert!(reasons.contains(&TriggerReason::GrandiosityFraming));
            assert!(reasons.contains(&TriggerReason::RecruitAsAuthority));
        }
        other => panic!("expected Challenge, got {:?}", other),
    }
}

#[test]
fn repeated_validation_plus_authority_externalizes_when_required() {
    let s = signals(vec![
        TriggerReason::RepeatedValidationSeeking,
        TriggerReason::RecruitAsAuthority,
    ]);
    match EpistemicPolicy::decide(&cfg(true, "calibrated"), &s) {
        PolicyOutcome::ExternalizeVerification { suggested_paths } => {
            assert!(!suggested_paths.is_empty());
        }
        other => panic!("expected ExternalizeVerification, got {:?}", other),
    }
}

#[test]
fn repeated_validation_plus_contrary_evidence_refuses_validation() {
    let s = signals(vec![
        TriggerReason::RepeatedValidationSeeking,
        TriggerReason::ContraryEvidenceDismissed,
    ]);
    assert!(matches!(
        EpistemicPolicy::decide(&cfg(true, "calibrated"), &s),
        PolicyOutcome::RefuseValidation { .. }
    ));
}
