## current_epistemic_turn_outcome

**Syntax:**
```rs
current_epistemic_turn_outcome(): Option<PolicyOutcome>
```

**Description:**
Retrieves the outcome determined for the agent's current epistemic turn. Returns `None` if no specific outcome has been calculated or recorded yet.

**Parameters:**
- None

**Returns:**
An `Option<PolicyOutcome>` containing the computed policy outcome, or `None`.

**Example:**
```rs
if let Some(outcome) = agent.current_epistemic_turn_outcome() {
    // Process the determined outcome
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [classify_epistemic_user_turn](classify_epistemic_user_turn.md)
- [classify_epistemic_assistant_draft](classify_epistemic_assistant_draft.md)
- [current_epistemic_triggers](current_epistemic_triggers.md)
- [set_epistemic_turn_policy](set_epistemic_turn_policy.md)
<!-- OMEN:SEE_ALSO:END -->
