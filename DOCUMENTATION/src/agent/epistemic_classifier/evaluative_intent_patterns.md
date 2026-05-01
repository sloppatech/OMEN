## evaluative_intent_patterns

**Syntax:**
```rs
fn evaluative_intent_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a lazily initialized, thread-safe collection of regular expressions designed to detect evaluative or critical intent in user input. The compiled patterns match keywords and phrases related to requesting critiques, opinions, or identifying flaws.

**Returns:**
A static reference (`&'static Vec<Regex>`) to the vector of regex patterns. The static lifetime ensures the reference remains valid for the duration of the program, and lazy initialization guarantees the vector is constructed only on first access.

**Example:**
```rs
let patterns = evaluative_intent_patterns();
for pattern in patterns {
    if pattern.is_match("What do you think?") {
        // Intent detected
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [has_related_recent_claim](has_related_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
