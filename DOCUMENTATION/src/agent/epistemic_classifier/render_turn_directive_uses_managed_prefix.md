## render_turn_directive_uses_managed_prefix

**Syntax:**
```rs
fn render_turn_directive_uses_managed_prefix()
```

**Description:**
This function serves as an internal verification routine to ensure that the `render_turn_directive` helper correctly formats a specific "Challenge" policy outcome. It asserts that the resulting rendered string includes the necessary managed prefix (`[EPISTEMIC_POLICY]`) and mode identifier (`Mode: Challenge`).

**Example:**
```rs
// This function is typically called during testing to validate rendering logic,
// ensuring proper formatting for PolicyOutcome::Challenge.
render_turn_directive_uses_managed_prefix();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [render_turn_directive](render_turn_directive.md)
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
