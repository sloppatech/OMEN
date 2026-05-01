## authority_patterns

**Syntax:**
```rs
authority_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static vector containing regular expressions designed to identify common linguistic patterns associated with demanding validation or citing external authorities (e.g., "back me up," mentioning specific professional groups).

**Returns:**
A reference to an immutable, static vector of compiled `regex::Regex` objects used for pattern matching against text input.

**Example:**
```rs
use regex::Regex;
// ...
let patterns = authority_patterns();
if let Some(pattern) = patterns.get(0) {
    println!("Found match: {}", pattern.is_match("Please back me up on this claim."));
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
