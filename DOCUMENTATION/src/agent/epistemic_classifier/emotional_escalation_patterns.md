## emotional_escalation_patterns

**Syntax:**
```rs
fn emotional_escalation_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static vector containing regular expressions designed to identify phrases indicative of acute emotional distress, panic, or rapid negative psychological escalation in text.

**Returns:**
A reference to a static `Vec<Regex>` that holds the compiled patterns used for detecting emotionally volatile language.

**Example:**
```rs
let patterns = emotional_escalation_patterns();
if let Some(regex) = patterns.get(0) {
    println!("Pattern found: {}", regex.find("panicking").is_some()); // Output: true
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
