## certainty_score

**Syntax:**
```rs
fn certainty_score(text: &str) -> u8
```

**Description:**
Calculates a score representing the text's perceived certainty by counting how many predefined certainty patterns are found within the input string.

**Parameters:**
- `text` — The string content to be analyzed for certainty patterns.

**Returns:**
An unsigned 8-bit integer (u8) representing the minimum count of matching certainty patterns found in the text.

**Example:**
```rs
// Assuming certain patterns are defined and available globally or within scope
let score = certainty_score("I am very sure this is true.");
// The returned 'score' depends on how many predefined patterns match (e.g., "very sure", "definitely")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [certainty_patterns](certainty_patterns.md)
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
