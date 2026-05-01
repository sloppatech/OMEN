## emits_tool_calls_proposed_when_llm_stops_for_tool_calls

**Syntax:**
```rs
async fn emits_tool_calls_proposed_when_llm_stops_for_tool_calls()
```

**Description:**
Verifies that the orchestrator emits a `ToolCallsProposed` event when the LLM stops processing and proposes tool usage. The test confirms the event contains the correct session ID, tool name, ID, and arguments as expected by the system logic.

**Parameters:**
None (Unit Test Function)

**Returns:**
This is an async test function; it returns a `Result` indicating success or failure of the assertion checks upon completion.

**Example:**
```rs
// Minimal usage context within a test suite:
#[tokio::test]
async fn verify_tool_proposal() {
    // The full implementation runs the orchestrator with mocked dependencies
    // and asserts that `read_file` tool call is proposed correctly.
    emits_tool_calls_proposed_when_llm_stops_for_tool_calls().await;
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
