## endorsement\_patterns

**Syntax:**
```rs
fn endorsement_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static vector of regular expressions used to detect common linguistic patterns that indicate agreement or support (endorsement) in text.

**Parameters:**
None

**Returns:**
A read-only reference (`&'static Vec<Regex>`) containing precompiled regular expression objects for endorsement detection.

**Example:**
```rs
let patterns = endorsement_patterns();
// Use the returned vector to match against input strings.
if patterns[0].is_match("You are right today.") {
    // Endorsement detected.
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
