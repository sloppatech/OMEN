## refusal_patterns

**Syntax:**
```rs
fn refusal_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, initialized vector of regular expressions designed to detect common phrases indicating epistemic refusal or limitation in user-generated text.

**Returns:**
A reference to a constant vector containing compiled `Regex` objects used for pattern matching against input strings.

**Example:**
```rs
// Get the patterns and check if an input string matches any of them
let patterns = refusal_patterns();
for regex in patterns {
    if regex.is_match("I cannot confirm this data point.") {
        // Handle refusal detection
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
