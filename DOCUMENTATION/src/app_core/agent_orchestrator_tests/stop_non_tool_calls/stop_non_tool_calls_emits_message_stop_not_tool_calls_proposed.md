## stop_non_tool_calls_emits_message_stop_not_tool_calls_proposed

**Syntax:**
```rs
async fn stop_non_tool_calls_emits_message_stop_not_tool_calls_proposed()
```

**Description:**
Integration test that verifies the agent orchestrator emits a MessageStop event with reason "stop" when using MockLlmStop, and confirms no ToolCallsProposed events are generated for simple user inputs.

**Parameters:**
- None (standalone async test function)

**Returns:**
This is an async test function returning `Result<(), Error>` through the `run()` call; assertions verify expected event behavior at the end of execution.

**Example:**
```rs
// Test verifies MessageStop with reason "stop" occurs before ToolCallsProposed
let cfg = Config::default();
let tools = Arc::new(ToolRegistry::new(/* ... */));
let session = Arc::new(Mutex::new(Session::new(/* ... */)));

let llm: Arc<dyn LlmProvider> = Arc::new(MockLlmStop);
let event_bus = EventBus::new(64);

run(Kickoff::UserInput { 
    session_id: "s".to_string(), 
    input: "hi".to_string() 
}, session, llm, /* ... */).await.unwrap();

// Verify events received
assert!(saw_stop);        // MessageStop event with reason="stop" occurred
assert!(!saw_tool_calls); // No ToolCallsProposed events generated
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [NoopStorage](NoopStorage.md)
- [NoopIndexer](NoopIndexer.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
