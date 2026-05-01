## challenge_patterns

**Syntax:**
```rs
fn challenge_patterns() -> &'static Vec<Regex>
```

**Description:**
Retrieves a static, compiled list of regular expressions designed to identify common phrases used in discourse that signal skepticism or challenges to evidence/conclusions.

**Parameters:**
None

**Returns:**
A reference (`&'static Vec<Regex>`) containing pre-compiled `regex` objects ready for pattern matching.

**Example:**
```rs
let patterns = challenge_patterns();
if let Some(pattern) = patterns.get(0) {
    println!("Found match: {}", pattern.is_match("I don't think that is correct"));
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
