## extraordinary_patterns

**Syntax:**
```rs
fn extraordinary_patterns() -> &'static Vec<Regex>
```

**Description:**
Returns a static, pre-compiled vector of regular expressions designed to detect common tropes and themes related to "extraordinary" characters or plot devices within text.

**Returns:**
A reference (`&'static Vec<Regex>`) to the initialized vector containing several compiled regex patterns.

**Example:**
```rs
let patterns = extraordinary_patterns();
// Use the returned vector to check input text against known tropes
for pattern in patterns.iter() {
    if pattern.is_match("The Chosen One appeared.") {
        println!("Detected an extraordinary pattern.");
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
