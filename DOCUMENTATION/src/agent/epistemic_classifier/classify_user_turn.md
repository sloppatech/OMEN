## classify_user_turn

**Syntax:**
```rs
fn classify_user_turn(
    &self,
    user_input: &str,
    state: &EpistemicSessionState,
) -> EpistemicSignals
```

**Description:**
Analyzes a user's input text against various patterns and the current session state to determine specific epistemic signals and potential behavioral triggers.

**Parameters:**
- `user_input` — The raw textual input provided by the user during the session.
- `state` — The comprehensive record of the ongoing session, including prior claims and deescalation status.

**Returns:**
An `EpistemicSignals` struct detailing whether emotional or crisis signals are present, and a list of specific behavioral triggers detected in the turn.

**Example:**
```rs
// Assuming 'classifier' is an instance of the classifier struct
let signals = classifier.classify_user_turn(
    "The moon landing was faked!", 
    &session_state
);

if signals.triggers.contains(&TriggerReason::UnsupportedExtraordinaryClaim) {
    // Handle extraordinary claim logic
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [classify_user_turn](classify_user_turn_2.md)
- [validation_patterns](validation_patterns.md)
- [extraordinary_patterns](extraordinary_patterns.md)
- [authority_patterns](authority_patterns.md)
- [contrary_evidence_patterns](contrary_evidence_patterns.md)
<!-- OMEN:SEE_ALSO:END -->
