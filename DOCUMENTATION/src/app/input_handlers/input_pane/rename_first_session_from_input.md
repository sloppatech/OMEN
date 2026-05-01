## rename_first_session_from_input

**Syntax:**
```rs
async fn rename_first_session_from_input(&mut self, input_raw: &str)
```

**Description:**
Renames the current session using a truncated version of the provided input string if no user messages are present in the chat history.

**Parameters:**
- `input_raw` — The raw string used to derive the new session name (truncated to 60 characters).

**Example:**
```rs
// Renames the active session based on the input text
input_pane.rename_first_session_from_input("Initial prompt for my new chat").await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_paste_input](handle_paste_input.md)
- [sync_input_to_archon](sync_input_to_archon.md)
- [handle_input_pane_input](handle_input_pane_input.md)
- [submit_input_buffer](submit_input_buffer.md)
- [should_prompt_for_missing_model](should_prompt_for_missing_model.md)
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [present_model_prompt](present_model_prompt.md)
- [build_turn_context](build_turn_context.md)
<!-- OMEN:SEE_ALSO:END -->
