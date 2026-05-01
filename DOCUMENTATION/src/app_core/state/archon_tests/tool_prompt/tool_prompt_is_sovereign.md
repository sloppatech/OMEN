## tool_prompt_is_sovereign

**Syntax:**
```rs
fn tool_prompt_is_sovereign()
```

**Description:**
Unit test verifying state transitions during tool prompt interactions. Ensures `ArchonState` correctly handles presentation, index updates via UI events, and cleanup upon decision confirmation or denial.

**Example:**
```rs
// Simulate tool prompt flow within ArchonState
let call = ToolCall { name: "file_read", ... };
state.apply(&AppEvent::Domain(DomainEvent::ToolPromptPresented { session_id, call }));
assert!(state.pending_tool_call.is_some());

state.apply(&UIEvent::ToolPromptIndexSet(2));
state.apply(&AppEvent::Domain(DomainEvent::ToolDecisionConfirmed { ... }));
assert!(state.pending_tool_call.is_none());
```
