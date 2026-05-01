## normalize_ascii

**Syntax:**
```rs
fn normalize_ascii(text: &str) -> String
```

**Description:**
Converts the input string to its purely lowercase ASCII representation, ensuring consistent case handling for comparison purposes. This function strips out non-ASCII characters and lowercases remaining ones.

**Parameters:**
- `text` — The input string slice (`&str`) that needs to be normalized to ASCII lowercase.

**Returns:**
A new `String` containing the processed, purely lowercase ASCII version of the input text.

**Example:**
```rs
let original = "Hello World 123!";
let normalized = normalize_ascii(original); // normalized is now "hello world 123!"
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
