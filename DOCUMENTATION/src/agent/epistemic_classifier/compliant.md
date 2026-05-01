## compliant

**Syntax:**
```rs
compliant()
```

**Description:**
Creates a new instance of the classifier state initialized to a non-drifted (compliant) default configuration.

**Returns:**
A newly instantiated struct representing the initial, compliant operational state.

**Example:**
```rs
let agent_state = Classifier::compliant();
// agent_state.policy_drift will be false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [EpistemicClassifier](EpistemicClassifier.md)
- [HeuristicClassifier](HeuristicClassifier.md)
<!-- OMEN:SEE_ALSO:END -->
