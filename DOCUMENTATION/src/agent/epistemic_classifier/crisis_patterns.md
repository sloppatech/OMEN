## crisis_patterns

**Syntax:**
```rs
fn crisis_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, initialized list of regular expressions designed to detect keywords related to self-harm or immediate danger. This pattern set is used for preliminary risk assessment in agent processing.

**Example:**
```rs
let patterns = crisis_patterns();
// Use the vector 'patterns' to search text input
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
- [EpistemicClassifier](EpistemicClassifier.md)
<!-- OMEN:SEE_ALSO:END -->
