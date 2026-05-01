## empty_stop_completion_falls_back_to_visible_assistant_message

**Syntax:**
```rs
async fn empty_stop_completion_falls_back_to_visible_assistant_message()
```

**Description:**
Tests that when an underlying LLM provider stops generating content prematurely (an "empty stop"), the agent orchestrator correctly handles the failure by logging a visible fallback message in the assistant's chat history.

**Example:**
This function is designed as an integration test and does not require external usage examples.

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
