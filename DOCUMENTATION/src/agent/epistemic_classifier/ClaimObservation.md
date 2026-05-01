## ClaimObservation

**Syntax:**
```rs
struct ClaimObservation {
    fingerprint: String,
    certainty: u8,
}
```

**Description:**
A structure used to represent an observed claim, containing a unique identifier and a measure of confidence regarding its accuracy.

**Parameters:**
N/A (Struct definition)

**Returns:**
N/A

**Example:**
```rs
let observation = ClaimObservation {
    fingerprint: "ABC123XYZ".to_string(),
    certainty: 95, // Represents 95% certainty
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
- [EpistemicClassifier](EpistemicClassifier.md)
- [HeuristicClassifier](HeuristicClassifier.md)
<!-- OMEN:SEE_ALSO:END -->
