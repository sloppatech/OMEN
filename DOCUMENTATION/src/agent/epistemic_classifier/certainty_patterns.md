## certainty_patterns

**Syntax:**
```rs
fn certainty_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, compiled list of regular expressions designed to identify linguistic patterns indicating high levels of speaker certainty or conviction in the input text.

**Returns:**
A reference to a vector containing precompiled `Regex` objects used for matching certainty indicators.

**Example:**
```rs
let patterns = certainty_patterns();
// Check if "absolutely certain" matches any defined pattern
if patterns[0].is_match("This is absolutely certain.") {
    println!("High certainty detected.");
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
