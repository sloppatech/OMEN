## sync_input_to_archon

**Syntax:**
```rs
fn sync_input_to_archon(&mut self)
```

**Description:**
Synchronizes the current contents of the input buffer to the application core by publishing a UI input edit event.

**Parameters:**
- `self` — A mutable reference to the input pane handler instance.

**Example:**
```rs
input_pane.sync_input_to_archon();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_paste_input](handle_paste_input.md)
- [handle_input_pane_input](handle_input_pane_input.md)
- [submit_input_buffer](submit_input_buffer.md)
- [rename_first_session_from_input](rename_first_session_from_input.md)
- [should_prompt_for_missing_model](should_prompt_for_missing_model.md)
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [present_model_prompt](present_model_prompt.md)
- [build_turn_context](build_turn_context.md)
<!-- OMEN:SEE_ALSO:END -->
