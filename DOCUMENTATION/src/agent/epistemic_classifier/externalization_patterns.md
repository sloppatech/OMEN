## externalization_patterns

**Syntax:**
```rs
externalization_patterns()
```

**Description:**
Retrieves a predefined static collection of regular expressions used to detect linguistic markers that indicate external verification, consultation, or reliance on specialized outside sources within text analysis.

**Returns:**
A reference to a vector (`&'static Vec<Regex>`) containing compiled regular expression objects suitable for pattern matching against textual input.

**Example:**
```rs
// Get the patterns and iterate through them to test a string
let patterns = externalization_patterns();
for regex in patterns.iter() {
    if regex.is_match("The source said it needs verification.") {
        println!("Pattern matched: External evidence required.");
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
