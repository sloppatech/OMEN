## start_chat_turn

**Syntax:**
```rs
async fn start_chat_turn(&mut self, input_raw: String, turn_context: Option<String>)
```

**Description:**
Initiates a new chat interaction by dispatching a start command and updating the UI state for generation. It also handles asynchronous vector database upserting if a database is available.

**Parameters:**
- `input_raw` — The raw string content of the user's input.
- `turn_context` — Optional context information related to the current chat turn.

**Example:**
```rs
self.start_chat_turn("Hello, world!".to_string(), None).await;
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
- [present_model_prompt](present_model_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
