## validation_patterns

**Syntax:**
```rs
validation_patterns()
```

**Description:**
Retrieves a static, precompiled vector of regular expressions used to identify patterns indicating epistemic uncertainty, requests for confirmation, or appeals for external validation in natural language text.

**Returns:**
A reference (`&'static Vec<Regex>`) to the compiled list of regex patterns.

**Example:**
```rs
let patterns = validation_patterns();
// Use the vector to search input text
for pattern in patterns {
    println!("Checking against pattern: {}", pattern);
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
