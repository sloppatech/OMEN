## should_prompt_for_missing_model

**Syntax:**
```rs
fn should_prompt_for_missing_model(&self) -> bool
```

**Description:**
Determines whether the application should notify the user about a missing model, provided that a load request has not already been declined.

**Returns:**
`true` if no model ID is currently loaded and the loading process has not been explicitly declined; otherwise, `false`.

**Example:**
```rs
if input_pane.should_prompt_for_missing_model() {
    self.trigger_missing_model_alert();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_paste_input](handle_paste_input.md)
- [sync_input_to_archon](sync_input_to_archon.md)
- [handle_input_pane_input](handle_input_pane_input.md)
- [submit_input_buffer](submit_input_buffer.md)
- [rename_first_session_from_input](rename_first_session_from_input.md)
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [present_model_prompt](present_model_prompt.md)
- [build_turn_context](build_turn_context.md)
<!-- OMEN:SEE_ALSO:END -->
