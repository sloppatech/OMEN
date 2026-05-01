## handle_paste_input

**Syntax:**
```rs
pub(in crate::app) async fn handle_paste_input(&mut self, text: &str)
```

**Description:**
Processes pasted text by normalizing the input and inserting it into the input pane at the cursor position. The operation is aborted if a generation process is currently active.

**Parameters:**
- `text` — The raw string slice containing the content to be pasted.

**Example:**
```rs
// Pastes normalized text into the current input field
await handler.handle_paste_input("Sample text from clipboard");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sync_input_to_archon](sync_input_to_archon.md)
- [handle_input_pane_input](handle_input_pane_input.md)
- [submit_input_buffer](submit_input_buffer.md)
- [rename_first_session_from_input](rename_first_session_from_input.md)
- [should_prompt_for_missing_model](should_prompt_for_missing_model.md)
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [present_model_prompt](present_model_prompt.md)
- [build_turn_context](build_turn_context.md)
<!-- OMEN:SEE_ALSO:END -->
