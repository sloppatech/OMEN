## render_turn_directive

**Syntax:**
```rs
render_turn_directive(outcome: &PolicyOutcome) -> Option<String>
```

**Description:**
Translates a structured `PolicyOutcome` into a formatted, machine-readable directive string that guides the agent's conversational behavior. This output is typically prepended with an epistemic policy marker (`[EPISTEMIC_POLICY]`).

**Parameters:**
- `outcome`: A reference to the determined `PolicyOutcome`, which dictates the required conversational stance (e.g., Challenge, RefuseValidation).

**Returns:**
An `Option<String>` containing the formatted directive string if a policy mode is active; otherwise, it returns `None` (typically for `Proceed`).

**Example:**
```rs
// Assuming 'outcome' is PolicyOutcome::Challenge { reasons: [...] }
let directive = render_turn_directive(&outcome);
// Returns: Some("[EPISTEMIC_POLICY]\nMode: Challenge\nDirective:\n- Challenge the user's premise directly and calmly.\n...")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [format_triggers](format_triggers.md)
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
