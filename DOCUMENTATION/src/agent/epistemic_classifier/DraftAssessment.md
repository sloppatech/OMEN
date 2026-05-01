## DraftAssessment

**Syntax:**
```rs
pub struct DraftAssessment {
    pub policy_drift: bool,
}
```

**Description:**
A container used to hold an assessment of a draft's readiness or compliance status. It specifically tracks whether policy drift has been detected.

**Example:**
```rs
let assessment = DraftAssessment {
    policy_drift: false, // Indicates the draft is currently compliant with policy standards.
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [compliant](compliant.md)
- [EpistemicClassifier](EpistemicClassifier.md)
- [HeuristicClassifier](HeuristicClassifier.md)
<!-- OMEN:SEE_ALSO:END -->
