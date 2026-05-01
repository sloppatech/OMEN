## model_switch_prompt_target

**Syntax:**
```rs
fn model_switch_prompt_target(&self) -> Option<String>
```

**Description:**
Determines if a prompt should be presented to the user to switch models by comparing the currently loaded model with the target configuration.

**Returns:**
`Some(String)` containing the ID of the target model if a switch is required and no load has been declined; otherwise, `None`.

**Example:**
```rs
if let Some(target_id) = input_pane.model_switch_prompt_target() {
    // Trigger UI prompt to switch to target_id
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_paste_input](handle_paste_input.md)
- [sync_input_to_archon](sync_input_to_archon.md)
- [handle_input_pane_input](handle_input_pane_input.md)
- [submit_input_buffer](submit_input_buffer.md)
- [rename_first_session_from_input](rename_first_session_from_input.md)
- [should_prompt_for_missing_model](should_prompt_for_missing_model.md)
- [present_model_prompt](present_model_prompt.md)
- [build_turn_context](build_turn_context.md)
<!-- OMEN:SEE_ALSO:END -->
