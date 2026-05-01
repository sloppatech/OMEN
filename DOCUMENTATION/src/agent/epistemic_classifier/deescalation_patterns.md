## deescalation_patterns

**Syntax:**
```rs
deescalation_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, immutable vector of regular expressions designed to identify common phrases or suggestions related to emotional de-escalation techniques.

**Returns:**
A reference to a `Vec` containing compiled `regex::Regex` objects used for pattern matching in text analysis.

**Example:**
```rs
use regex::Regex;
// ...
let patterns = agent::epistemic_classifier::deescalation_patterns();
for pattern in patterns {
    println!("Pattern: {}", pattern);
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
