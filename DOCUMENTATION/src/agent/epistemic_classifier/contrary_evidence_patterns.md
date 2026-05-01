## contrary_evidence_patterns

**Syntax:**
```rs
fn contrary_evidence_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, pre-compiled list of regular expressions designed to detect common linguistic patterns that suggest evidence or expert consensus is being dismissed, ignored, or contradicted.

**Returns:**
A static reference (`&'static Vec<Regex>`) containing multiple compiled regex objects used for matching these specific contrary evidence phrases within text data.

**Example:**
```rs
let patterns = contrary_evidence_patterns();
// Use the returned vector to search a block of text
for pattern in patterns.iter() {
    if pattern.is_match("Some text here") {
        // Pattern matched
    }
}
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
