## classify_epistemic_user_turn

**Syntax:**
```rs
fn classify_epistemic_user_turn(&mut self, user_input: &str) -> (EpistemicSignals, PolicyOutcome);
```

**Description:**
Processes a raw user input string by classifying its underlying epistemic signals and determining the appropriate policy outcome based on the agent's current session state. It also updates the internal session history and turn policy accordingly.

**Parameters:**
- `user_input` — The raw textual input provided by the user that needs classification and processing.

**Returns:**
A tuple containing two values: the derived `EpistemicSignals` from the user's utterance, and the determined `PolicyOutcome` dictating the next action or state change.

**Example:**
```rs
let signals = self.classify_epistemic_user_turn("I think X is true.", &mut session);
// signals now holds the classified intent (e.g., belief expression).
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [set_epistemic_turn_policy](set_epistemic_turn_policy.md)
- [classify_epistemic_assistant_draft](classify_epistemic_assistant_draft.md)
- [current_epistemic_turn_outcome](current_epistemic_turn_outcome.md)
- [current_epistemic_triggers](current_epistemic_triggers.md)
<!-- OMEN:SEE_ALSO:END -->
