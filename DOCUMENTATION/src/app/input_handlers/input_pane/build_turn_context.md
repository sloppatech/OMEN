## build_turn_context

**Syntax:**
```rs
async fn build_turn_context(&mut self, input_raw: &str) -> Option<String>
```

**Description:**
Aggregates retrieval-based context blocks by querying memory history and the vector database for a given user input.

**Parameters:**
- `input_raw` — The raw string input used as a query for both memory and vector database lookups.

**Returns:**
An `Option<String>` containing all retrieved context blocks joined by double newlines, or `None` if no context was gathered.

**Example:**
```rs
let context = pane.build_turn_context("Analyze the recent logs.").await;

if let Some(ctx) = context {
    // Proceed with processing the assembled context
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
- [model_switch_prompt_target](model_switch_prompt_target.md)
- [present_model_prompt](present_model_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
