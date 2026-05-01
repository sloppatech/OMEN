## matches_any

**Syntax:**
```rs
fn matches_any(patterns: &[Regex], text: &str) -> bool
```

**Description:**
Checks if any of the provided regular expression patterns successfully match the given input text. This function returns true immediately upon finding the first successful match.

**Parameters:**
- `patterns` — A slice of compiled regular expressions (`&[Regex]`) to test against the text.
- `text` — The string (`&str`) that will be tested for matches.

**Returns:**
A boolean value indicating whether at least one pattern matched the input text.

**Example:**
```rs
use regex::Regex;

let patterns = vec![Regex::new(r"\d+"), Regex::new(r"apple")];
let text_to_check = "I saw 12 apples.";

// Returns true because both patterns match (12 and apple)
assert!(matches_any(&patterns, text_to_check)); 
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
