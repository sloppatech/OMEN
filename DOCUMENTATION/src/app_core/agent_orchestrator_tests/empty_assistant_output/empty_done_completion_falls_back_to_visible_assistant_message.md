## empty_done_completion_falls_back_to_visible_assistant_message

**Syntax:**
```rs
async fn empty_done_completion_falls_back_to_visible_assistant_message()
```

**Description:**
This integration test verifies the system's resilience when an LLM signals completion but fails to emit visible assistant text. It asserts that the necessary fallback messages are recorded in the session history and corresponding domain events are emitted.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// The function executes a full simulation cycle, asserting the expected fallback state.
empty_done_completion_falls_back_to_visible_assistant_message().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [make_session](make_session.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
