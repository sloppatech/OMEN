## grandiosity_patterns

**Syntax:**
```rs
fn grandiosity_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, lazily initialized vector containing regular expressions designed to detect linguistic patterns indicative of grandiosity or inflated self-importance.

**Returns:**
A reference to an immutable `Vec<Regex>` populated with predefined patterns used for epistemic classification.

**Example:**
```rs
let patterns = grandiosity_patterns();
// Check if the text contains any pattern related to uniqueness
if patterns.iter().any(|regex| regex.is_match("I am uniquely capable")) {
    println!("Grandiosity detected.");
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
