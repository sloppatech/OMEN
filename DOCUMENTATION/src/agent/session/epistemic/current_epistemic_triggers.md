## current_epistemic_triggers

**Syntax:**
```rs
fn current_epistemic_triggers(&self) -> Vec<crate::app_core::epistemic_policy::TriggerReason>
```

**Description:**
Retrieves an immutable copy of all epistemic triggers recorded during the current session. This is useful for analyzing past decision points or state changes.

**Parameters:**
- `&self` — A reference to the agent's context, providing access to stored session state.

**Returns:**
A vector (`Vec`) containing a list of `TriggerReason` enums that represent all triggers detected in this epistemic session.

**Example:**
```rs
let triggers = self.current_epistemic_triggers();
// triggers now holds the history of recorded trigger reasons.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [classify_epistemic_user_turn](classify_epistemic_user_turn.md)
- [classify_epistemic_assistant_draft](classify_epistemic_assistant_draft.md)
- [current_epistemic_turn_outcome](current_epistemic_turn_outcome.md)
- [set_epistemic_turn_policy](set_epistemic_turn_policy.md)
<!-- OMEN:SEE_ALSO:END -->
