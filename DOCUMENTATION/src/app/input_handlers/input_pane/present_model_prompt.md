## present_model_prompt

**Syntax:**
```rs
fn present_model_prompt(&self, model: String)
```

**Description:**
Triggers UI events to announce the presentation of a specific model and resets the prompt index to zero.

**Parameters:**
- `model` — The string identifier of the model being presented.

**Example:**
```rs
input_pane.present_model_prompt("gpt-4".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_paste_input](handle_paste_input.md)
- [sync_input_to_archon](sync_input_to_archon.md)
- [handle_input_pane_input](handle_input_pane_input.md)
- [submit_input_buffer](submit_input_buffer.md)
- [rename_first_session_from_input](rename_first_session_from_input.md)
- [should_prompt_for_missing_model](should_prompt_for_missing_model.md)
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [build_turn_context](build_turn_context.md)
<!-- OMEN:SEE_ALSO:END -->
