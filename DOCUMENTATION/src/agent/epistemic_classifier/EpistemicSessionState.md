## EpistemicSessionState

**Syntax:**
```rs
pub struct EpistemicSessionState {
    recent_claims: VecDeque<ClaimObservation>,
    pub repeated_validation_streak: usize,
    pub certainty_escalation_streak: usize,
    pub last_triggers: Vec<TriggerReason>,
    pub last_outcome: Option<String>,
    pub deescalation_turns_remaining: usize,
}
```

**Description:**
Manages the internal state and historical context of an epistemic session. This struct tracks recent claims, current streaks, and progression metrics used for classifying conversational dynamics.

**Example:**
```rs
let initial_state = EpistemicSessionState {
    recent_claims: VecDeque::new(),
    repeated_validation_streak: 0,
    certainty_escalation_streak: 0,
    last_triggers: vec![],
    last_outcome: None,
    deescalation_turns_remaining: 5,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
- [EpistemicClassifier](EpistemicClassifier.md)
- [HeuristicClassifier](HeuristicClassifier.md)
<!-- OMEN:SEE_ALSO:END -->
