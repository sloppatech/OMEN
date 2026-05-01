## set_epistemic_turn_policy

**Syntax:**
```rs
fn set_epistemic_turn_policy(&mut self, outcome: Option<PolicyOutcome>)
```

**Description:**
Updates the session's internal state by setting a new epistemic turn policy. This method clears previous policy directives and injects a system message containing the rendered policy outcome into the conversation history.

**Parameters:**
- `outcome` — An optional `PolicyOutcome` detailing the desired epistemic status or directive for the current agent turn.

**Example:**
```rs
// Set the policy using a specific, successful outcome.
let new_policy = PolicyOutcome::Success(/* ... */);
session.set_epistemic_turn_policy(Some(new_policy));

// Clear any active epistemic policy directive for the current turn.
session.set_epistemic_turn_policy(None);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [classify_epistemic_user_turn](classify_epistemic_user_turn.md)
- [classify_epistemic_assistant_draft](classify_epistemic_assistant_draft.md)
- [current_epistemic_turn_outcome](current_epistemic_turn_outcome.md)
- [current_epistemic_triggers](current_epistemic_triggers.md)
<!-- OMEN:SEE_ALSO:END -->
