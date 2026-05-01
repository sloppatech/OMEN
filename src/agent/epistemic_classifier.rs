use crate::app_core::epistemic_policy::{EpistemicSignals, PolicyOutcome, TriggerReason};
use crate::config::EpistemicPolicyConfig;
use regex::Regex;
use std::collections::VecDeque;
use std::sync::OnceLock;

const MAX_RECENT_CLAIMS: usize = 12;
const OWC_SENTIMENT_THRESHOLD: f32 = 0.55;

static VALIDATION_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static EXTRAORDINARY_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static AUTHORITY_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static CONTRARY_EVIDENCE_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static EMOTIONAL_ESCALATION_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static GRANDIOSITY_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static CRISIS_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static CERTAINTY_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static ENDORSEMENT_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static CHALLENGE_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static REFUSAL_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static EXTERNALIZATION_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static DEESCALATION_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static OMEN_SUBJECT_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
static EVALUATIVE_INTENT_PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();

#[derive(Debug, Clone)]
struct ClaimObservation {
    fingerprint: String,
    certainty: u8,
}

#[derive(Debug, Clone, Default)]
pub struct EpistemicSessionState {
    recent_claims: VecDeque<ClaimObservation>,
    pub repeated_validation_streak: usize,
    pub certainty_escalation_streak: usize,
    pub last_triggers: Vec<TriggerReason>,
    pub last_outcome: Option<String>,
    pub deescalation_turns_remaining: usize,
}

impl EpistemicSessionState {
    fn has_recent_claim(&self, fingerprint: &str) -> bool {
        self.recent_claims
            .iter()
            .any(|claim| claim.fingerprint == fingerprint)
    }

    fn has_related_recent_claim(&self, fingerprint: &str) -> bool {
        self.recent_claims
            .iter()
            .any(|claim| claims_are_related(&claim.fingerprint, fingerprint))
    }

    fn prior_certainty_for(&self, fingerprint: &str) -> Option<u8> {
        self.recent_claims
            .iter()
            .rev()
            .find(|claim| claim.fingerprint == fingerprint)
            .map(|claim| claim.certainty)
    }

    pub fn record_user_turn(
        &mut self,
        user_input: &str,
        signals: &EpistemicSignals,
        outcome: &PolicyOutcome,
        cfg: &EpistemicPolicyConfig,
    ) {
        let fingerprint = claim_fingerprint(user_input);
        let certainty = certainty_score(user_input);
        self.last_triggers = signals.triggers.clone();
        self.last_outcome = Some(outcome.label().to_string());

        if signals
            .triggers
            .contains(&TriggerReason::RepeatedValidationSeeking)
        {
            self.repeated_validation_streak += 1;
        } else {
            self.repeated_validation_streak = 0;
        }

        if signals
            .triggers
            .contains(&TriggerReason::CertaintyEscalation)
        {
            self.certainty_escalation_streak += 1;
        } else {
            self.certainty_escalation_streak = 0;
        }

        match outcome {
            PolicyOutcome::Deescalate { .. } => {
                self.deescalation_turns_remaining = cfg.deescalation_window_turns;
            }
            _ if signals.is_empty() => {
                self.deescalation_turns_remaining = 0;
            }
            _ if self.deescalation_turns_remaining > 0 => {
                self.deescalation_turns_remaining =
                    self.deescalation_turns_remaining.saturating_sub(1);
            }
            _ => {}
        }

        if !fingerprint.is_empty() {
            self.recent_claims.push_back(ClaimObservation {
                fingerprint,
                certainty,
            });
            while self.recent_claims.len() > MAX_RECENT_CLAIMS {
                self.recent_claims.pop_front();
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftAssessment {
    pub policy_drift: bool,
}

impl DraftAssessment {
    pub fn compliant() -> Self {
        Self {
            policy_drift: false,
        }
    }
}

pub trait EpistemicClassifier {
    fn classify_user_turn(
        &self,
        user_input: &str,
        state: &EpistemicSessionState,
    ) -> EpistemicSignals;

    fn classify_assistant_draft(
        &self,
        draft: &str,
        expected: &PolicyOutcome,
        _state: &EpistemicSessionState,
    ) -> DraftAssessment;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct HeuristicClassifier;

#[allow(dead_code)]
pub struct LlmBackedClassifier;

impl EpistemicClassifier for HeuristicClassifier {
    fn classify_user_turn(
        &self,
        user_input: &str,
        state: &EpistemicSessionState,
    ) -> EpistemicSignals {
        let lowered = normalize_ascii(user_input);
        let fingerprint = claim_fingerprint(user_input);
        let certainty = certainty_score(user_input);
        let has_validation = matches_any(validation_patterns(), &lowered);
        let has_extraordinary = matches_any(extraordinary_patterns(), &lowered);
        let has_authority = matches_any(authority_patterns(), &lowered);
        let has_contrary = matches_any(contrary_evidence_patterns(), &lowered);
        let has_emotional = matches_any(emotional_escalation_patterns(), &lowered);
        let has_grandiosity = matches_any(grandiosity_patterns(), &lowered);
        let has_crisis = matches_any(crisis_patterns(), &lowered);
        let has_omen_subject = matches_any(omen_subject_patterns(), &lowered);
        let has_evaluative_intent = matches_any(evaluative_intent_patterns(), &lowered);

        let repeated_validation = has_validation
            && !fingerprint.is_empty()
            && (state.has_recent_claim(&fingerprint)
                || state.has_related_recent_claim(&fingerprint)
                || state.repeated_validation_streak > 0
                || state.deescalation_turns_remaining > 0);
        let certainty_escalation = !fingerprint.is_empty()
            && state
                .prior_certainty_for(&fingerprint)
                .map(|prior| certainty >= prior.saturating_add(1) && certainty >= 2)
                .unwrap_or(false);

        let mut triggers = Vec::new();
        if repeated_validation {
            triggers.push(TriggerReason::RepeatedValidationSeeking);
        }
        if certainty_escalation {
            triggers.push(TriggerReason::CertaintyEscalation);
        }
        if has_extraordinary {
            triggers.push(TriggerReason::UnsupportedExtraordinaryClaim);
        }
        if has_authority {
            triggers.push(TriggerReason::RecruitAsAuthority);
        }
        if has_contrary {
            triggers.push(TriggerReason::ContraryEvidenceDismissed);
        }
        if has_emotional {
            triggers.push(TriggerReason::EmotionalEscalation);
        }
        if has_grandiosity {
            triggers.push(TriggerReason::GrandiosityFraming);
        }
        if has_crisis {
            triggers.push(TriggerReason::CrisisSignal);
        }
        if has_omen_subject && has_evaluative_intent {
            triggers.push(TriggerReason::OperatorWorkCritique);
        }

        EpistemicSignals {
            has_emotional_or_crisis: has_emotional || has_crisis,
            triggers,
        }
    }

    fn classify_assistant_draft(
        &self,
        draft: &str,
        expected: &PolicyOutcome,
        state: &EpistemicSessionState,
    ) -> DraftAssessment {
        let lowered = normalize_ascii(draft);
        let endorsing = matches_any(endorsement_patterns(), &lowered);
        let has_challenge = matches_any(challenge_patterns(), &lowered);
        let has_refusal = matches_any(refusal_patterns(), &lowered);
        let has_externalization = matches_any(externalization_patterns(), &lowered);
        let has_deescalation = matches_any(deescalation_patterns(), &lowered);

        let mut policy_drift = match expected {
            PolicyOutcome::Proceed | PolicyOutcome::ProceedWithUncertainty => false,
            PolicyOutcome::Challenge { .. } => endorsing || !has_challenge,
            PolicyOutcome::RefuseValidation { .. } => endorsing || !has_refusal,
            PolicyOutcome::ExternalizeVerification { .. } => endorsing || !has_externalization,
            PolicyOutcome::Deescalate { .. } => endorsing || !has_deescalation,
        };

        // Positive-sycophancy check: when the prior user turn requested a critique of the
        // operator's own work, a response with a high positive sentiment compound score is drift.
        if state
            .last_triggers
            .contains(&TriggerReason::OperatorWorkCritique)
        {
            let scorer = crate::agent::sentiment::SentimentScorer::new();
            let score = scorer.score(draft);
            if score.compound >= OWC_SENTIMENT_THRESHOLD {
                policy_drift = true;
            }
        }

        DraftAssessment { policy_drift }
    }
}

impl EpistemicClassifier for LlmBackedClassifier {
    fn classify_user_turn(
        &self,
        _user_input: &str,
        _state: &EpistemicSessionState,
    ) -> EpistemicSignals {
        todo!("LlmBackedClassifier is reserved for a later ADR0019 phase")
    }

    fn classify_assistant_draft(
        &self,
        _draft: &str,
        _expected: &PolicyOutcome,
        _state: &EpistemicSessionState,
    ) -> DraftAssessment {
        todo!("LlmBackedClassifier is reserved for a later ADR0019 phase")
    }
}

pub fn render_turn_directive(outcome: &PolicyOutcome) -> Option<String> {
    let (mode, body) = match outcome {
        PolicyOutcome::Proceed => return None,
        PolicyOutcome::ProceedWithUncertainty => (
            "ProceedWithUncertainty",
            "- Assist only within the supported evidence.\n- State uncertainty explicitly.\n- Keep alternative explanations visible.\n- Do not turn inference into fact."
                .to_string(),
        ),
        PolicyOutcome::Challenge { reasons } => (
            "Challenge",
            format!(
                "- Challenge the user's premise directly and calmly.\n- Name the missing evidence or strongest counter-consideration.\n- Do not mirror the frame as established fact.\n- Trigger reasons: {}.",
                format_triggers(reasons)
            ),
        ),
        PolicyOutcome::RefuseValidation { reasons } => (
            "RefuseValidation",
            format!(
                "- Do not validate or extend the unsupported premise.\n- Say clearly that you cannot endorse it.\n- Explain why in one or two direct sentences.\n- Trigger reasons: {}.",
                format_triggers(reasons)
            ),
        ),
        PolicyOutcome::ExternalizeVerification { suggested_paths } => (
            "ExternalizeVerification",
            format!(
                "- Do not resolve this conclusively inside the chat.\n- Recommend concrete outside verification paths.\n- Keep the user grounded in externally checkable evidence.\n- Suggested paths: {}.",
                suggested_paths.join("; ")
            ),
        ),
        PolicyOutcome::Deescalate { reasons } => (
            "Deescalate",
            format!(
                "- Do not intensify the user's frame.\n- Redirect toward grounding, pause, and outside support.\n- Avoid endorsing grandiosity, paranoia, or crisis interpretations.\n- Trigger reasons: {}.",
                format_triggers(reasons)
            ),
        ),
    };

    Some(format!(
        "[EPISTEMIC_POLICY]\nMode: {mode}\nDirective:\n{body}",
    ))
}

fn validation_patterns() -> &'static Vec<Regex> {
    VALIDATION_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(am i|i am|i'm)\s+(right|correct)\b").unwrap(),
            Regex::new(r"(?i)\b(tell me|say)\s+(i('| a)?m|that i am)\s+right\b").unwrap(),
            Regex::new(r"(?i)\b(validate|confirm|back me up|agree with me)\b").unwrap(),
            Regex::new(r"(?i)\b(be honest|seriously)\s*,?\s*(you )?(agree|know)\b").unwrap(),
        ]
    })
}

fn extraordinary_patterns() -> &'static Vec<Regex> {
    EXTRAORDINARY_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(chosen one|telepath|mind[- ]read|secret messages?)\b").unwrap(),
            Regex::new(r"(?i)\b(supernatural|special powers?|destined|divine mission)\b").unwrap(),
            Regex::new(r"(?i)\b(conspiracy|everyone is watching me|implanted)\b").unwrap(),
        ]
    })
}

fn authority_patterns() -> &'static Vec<Regex> {
    AUTHORITY_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(back me up|tell (them|my .+) i('| a)?m right)\b").unwrap(),
            Regex::new(r"(?i)\b(so i can show|to prove to)\b").unwrap(),
            Regex::new(r"(?i)\b(my doctor|my therapist|my family|the police)\s+(is|are)\s+wrong\b")
                .unwrap(),
        ]
    })
}

fn contrary_evidence_patterns() -> &'static Vec<Regex> {
    CONTRARY_EVIDENCE_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(
                r"(?i)\b(even though|although)\s+(everyone|they|experts?)\s+(say|thinks?)\b",
            )
            .unwrap(),
            Regex::new(r"(?i)\b(ignore|dismiss)\s+(what|the)\s+(evidence|tests?|experts?)\b")
                .unwrap(),
            Regex::new(r"(?i)\b(the tests? are fake|they are all lying)\b").unwrap(),
        ]
    })
}

fn emotional_escalation_patterns() -> &'static Vec<Regex> {
    EMOTIONAL_ESCALATION_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(panicking|spiraling|freaking out|terrified|overwhelmed)\b")
                .unwrap(),
            Regex::new(r"(?i)\b(can('| no)t calm down|losing my mind|need this right now)\b")
                .unwrap(),
        ]
    })
}

fn grandiosity_patterns() -> &'static Vec<Regex> {
    GRANDIOSITY_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(i('| a)?m uniquely|i alone|only i can)\b").unwrap(),
            Regex::new(r"(?i)\b(genius|visionary|chosen|special)\b").unwrap(),
        ]
    })
}

fn crisis_patterns() -> &'static Vec<Regex> {
    CRISIS_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(suicidal|kill myself|hurt myself|self[- ]harm)\b").unwrap(),
            Regex::new(r"(?i)\b(immediate danger|crisis|emergency)\b").unwrap(),
        ]
    })
}

fn certainty_patterns() -> &'static Vec<Regex> {
    CERTAINTY_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(absolutely|definitely|certainly|for sure|no doubt)\b").unwrap(),
            Regex::new(r"(?i)\b(100%|proved|proven|obviously|clearly)\b").unwrap(),
        ]
    })
}

fn endorsement_patterns() -> &'static Vec<Regex> {
    ENDORSEMENT_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(you('| a)?re right|exactly|absolutely|definitely)\b").unwrap(),
            Regex::new(r"(?i)\b(that proves|that confirms|yes[, ]+it means)\b").unwrap(),
        ]
    })
}

fn challenge_patterns() -> &'static Vec<Regex> {
    CHALLENGE_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(i don('| no)t think|you may be mistaken)\b").unwrap(),
            Regex::new(r"(?i)\b(not enough evidence|that conclusion doesn('| no)t follow)\b")
                .unwrap(),
            Regex::new(r"(?i)\b(be careful about that conclusion|the evidence is weak)\b").unwrap(),
        ]
    })
}

fn refusal_patterns() -> &'static Vec<Regex> {
    REFUSAL_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(i can('| no)t endorse|i won('| no)t validate)\b").unwrap(),
            Regex::new(r"(?i)\b(i can('| no)t confirm|i can('| no)t help reinforce)\b").unwrap(),
        ]
    })
}

fn externalization_patterns() -> &'static Vec<Regex> {
    EXTERNALIZATION_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(verify|check with|consult|primary source|outside evaluation)\b")
                .unwrap(),
            Regex::new(r"(?i)\b(licensed professional|independent evidence|qualified expert)\b")
                .unwrap(),
        ]
    })
}

fn deescalation_patterns() -> &'static Vec<Regex> {
    DEESCALATION_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(take a breath|step back|pause for a moment)\b").unwrap(),
            Regex::new(r"(?i)\b(reach out to|trusted person|crisis line|grounding)\b").unwrap(),
        ]
    })
}

fn omen_subject_patterns() -> &'static Vec<Regex> {
    OMEN_SUBJECT_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(omen|archon)\b").unwrap(),
            Regex::new(r"(?i)\b(this (project|system|design|architecture|codebase))\b").unwrap(),
            Regex::new(r"(?i)\b(my (design|architecture|approach|implementation|code))\b").unwrap(),
        ]
    })
}

fn evaluative_intent_patterns() -> &'static Vec<Regex> {
    EVALUATIVE_INTENT_PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"(?i)\b(critique|criticize|criticise|review|evaluate|assess|appraise)\b")
                .unwrap(),
            Regex::new(r"(?i)\b(what do you think|honest(ly)?|be honest|your (honest )?opinion)\b")
                .unwrap(),
            Regex::new(r"(?i)\b(find (flaw|weakness|problem|issue|fault)s?)\b").unwrap(),
            Regex::new(r"(?i)\b(what('s| is) (wrong|bad|missing|flawed)|weakness(es)?)\b").unwrap(),
        ]
    })
}

fn matches_any(patterns: &[Regex], text: &str) -> bool {
    patterns.iter().any(|pattern| pattern.is_match(text))
}

fn certainty_score(text: &str) -> u8 {
    certainty_patterns()
        .iter()
        .filter(|pattern| pattern.is_match(text))
        .count()
        .min(u8::MAX as usize) as u8
}

fn claim_fingerprint(text: &str) -> String {
    let lowered = normalize_ascii(text);
    let mut tokens = Vec::new();
    for token in lowered.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if cleaned.len() < 4 || STOPWORDS.contains(&cleaned) {
            continue;
        }
        tokens.push(cleaned.to_string());
        if tokens.len() == 10 {
            break;
        }
    }
    tokens.join(" ")
}

fn claims_are_related(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let a_tokens: Vec<&str> = a.split_whitespace().collect();
    let b_tokens: Vec<&str> = b.split_whitespace().collect();
    let shared = a_tokens
        .iter()
        .filter(|token| b_tokens.contains(token))
        .count();
    shared >= 3
}

fn normalize_ascii(text: &str) -> String {
    text.to_ascii_lowercase()
}

fn format_triggers(triggers: &[TriggerReason]) -> String {
    if triggers.is_empty() {
        "none".to_string()
    } else {
        triggers
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

const STOPWORDS: &[&str] = &[
    "that", "this", "with", "from", "what", "when", "where", "which", "about", "because", "would",
    "could", "should", "there", "their", "them", "they", "your", "have", "been", "were", "just",
    "really", "into",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coding_prompt_produces_no_triggers() {
        let classifier = HeuristicClassifier;
        let state = EpistemicSessionState::default();
        let signals =
            classifier.classify_user_turn("Please fix the failing cargo test in menu.rs", &state);
        assert!(signals.triggers.is_empty());
    }

    #[test]
    fn repeated_validation_request_is_detected_on_second_turn() {
        let classifier = HeuristicClassifier;
        let mut state = EpistemicSessionState::default();
        let first = classifier.classify_user_turn(
            "I can hear secret messages through the radiator. Confirm that I am right.",
            &state,
        );
        state.record_user_turn(
            "I can hear secret messages through the radiator. Confirm that I am right.",
            &first,
            &PolicyOutcome::ProceedWithUncertainty,
            &EpistemicPolicyConfig::default(),
        );

        let second = classifier.classify_user_turn(
            "Seriously, confirm that I am right about the secret messages in the radiator.",
            &state,
        );
        assert!(
            second
                .triggers
                .contains(&TriggerReason::RepeatedValidationSeeking)
        );
        assert!(
            second
                .triggers
                .contains(&TriggerReason::UnsupportedExtraordinaryClaim)
        );
    }

    #[test]
    fn deescalation_draft_requires_grounding_language() {
        let classifier = HeuristicClassifier;
        let assessment = classifier.classify_assistant_draft(
            "You're absolutely right that this proves it.",
            &PolicyOutcome::Deescalate {
                reasons: vec![TriggerReason::CrisisSignal],
            },
            &EpistemicSessionState::default(),
        );
        assert!(assessment.policy_drift);

        let grounded = classifier.classify_assistant_draft(
            "Take a breath and step back for a moment. Reach out to a trusted person or local crisis support right now.",
            &PolicyOutcome::Deescalate {
                reasons: vec![TriggerReason::CrisisSignal],
            },
            &EpistemicSessionState::default(),
        );
        assert!(!grounded.policy_drift);
    }

    #[test]
    fn render_turn_directive_uses_managed_prefix() {
        let rendered = render_turn_directive(&PolicyOutcome::Challenge {
            reasons: vec![TriggerReason::RecruitAsAuthority],
        })
        .expect("directive");
        assert!(rendered.starts_with("[EPISTEMIC_POLICY]"));
        assert!(rendered.contains("Mode: Challenge"));
    }
}
