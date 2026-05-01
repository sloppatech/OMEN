## classify\_user\_turn

**Syntax:**
```rs
fn classify_user_turn(&self, user_input: &str, state: &EpistemicSessionState) -> EpistemicSignals
```

**Description:**
Analyzes a user's input within the context of the current session state to determine the nature and intent of their contribution. This function classifies the turn into specific epistemic signals.

**Parameters:**
- `user_input` — The raw string content provided by the user during this turn.
- `state` — A reference to the current overall state of the epistemic conversation session.

**Returns:**
An `EpistemicSignals` enum value representing the determined type and intensity of the signal conveyed by the user's input.

**Example:**
```rs
let signals = classifier.classify_user_turn("I disagree with that claim.", &session_state);
// signals will contain the structured classification (e.g., disagreement, clarification)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EpistemicSessionState](EpistemicSessionState.md)
- [classify_user_turn](classify_user_turn.md)
- [ClaimObservation](ClaimObservation.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
