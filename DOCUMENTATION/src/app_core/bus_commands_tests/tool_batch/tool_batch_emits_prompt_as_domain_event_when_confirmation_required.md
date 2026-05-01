## tool_batch_emits_prompt_as_domain_event_when_confirmation_required

**Description:**
Verifies that when a security setting requires confirmation, executing a batch of tools triggers `ToolPromptCleared` followed by `ToolPromptPresented` domain events. The test ensures the event bus correctly signals the pending state before allowing execution to proceed under secure constraints.

**Example:**
```rs
// Minimal usage example within a test context
let (bus, event_bus, _llm, _storage, _indexer) = make_bus();
let mut rx = event_bus.subscribe();

{
    let mut sec = bus.security.write().await;
    sec.require_confirmation = true; // Enforce confirmation requirement
}

// Execute a tool batch that should trigger the prompt events
bus.execute(AgentCommand::BeginToolBatch {
    session_id: "s".to_string(),
    calls: vec![/* ToolCall definitions */],
})
.await
.unwrap();

let e1 = rx.try_recv().unwrap(); // Expect ToolPromptCleared
let e2 = rx.try_recv().unwrap(); // Expect ToolPromptPresented
```
