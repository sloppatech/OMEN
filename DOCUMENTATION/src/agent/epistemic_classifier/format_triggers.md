## format\_triggers

**Syntax:**
`fn format_triggers(triggers: &[TriggerReason]) -> String`

**Description:**
Converts a slice of `TriggerReason` enumerations into a comma-separated string representation. If the input slice is empty, it returns "none".

**Parameters:**
- `triggers`: A slice containing one or more `TriggerReason` values to be formatted.

**Returns:**
A single string representing the list of triggers, separated by ", ".

**Example:**
```rs
// Assuming TriggerReason::A and TriggerReason::B exist
let reasons = vec![TriggerReason::A, TriggerReason::B];
format_triggers(&reasons) // Returns "A, B"

format_triggers(&[])     // Returns "none"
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
