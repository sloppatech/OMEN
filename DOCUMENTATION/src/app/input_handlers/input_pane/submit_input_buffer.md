## submit_input_buffer

**Syntax:**
```rs
async fn submit_input_buffer(&mut self)
```

**Description:**
Processes the contents of the input buffer by handling snippet expansion, managing model selection prompts, and initiating new chat turns.

**Example:**
```rs
// Trigger the submission of the current input buffer
input_handler.submit_input_buffer().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sync_input_to_archon](sync_input_to_archon.md)
- [rename_first_session_from_input](rename_first_session_from_input.md)
- [should_prompt_for_missing_model](should_prompt_for_missing_model.md)
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [present_model_prompt](present_model_prompt.md)
- [build_turn_context](build_turn_context.md)
- [start_chat_turn](start_chat_turn.md)
- [handle_paste_input](handle_paste_input.md)
<!-- OMEN:SEE_ALSO:END -->
