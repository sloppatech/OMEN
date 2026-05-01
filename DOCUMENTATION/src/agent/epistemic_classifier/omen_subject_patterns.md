## omen_subject_patterns

**Syntax:**
```rs
fn omen_subject_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a lazily-initialized static reference to a vector of compiled regular expressions designed to detect specific architectural or systemic terminology.

**Returns:**
A `&'static Vec<Regex>` containing precompiled patterns for matching omen-related terminology.

**Example:**
```rs
let patterns = omen_subject_patterns();
for regex in patterns {
    if regex.is_match(input_text) {
        // handle match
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
