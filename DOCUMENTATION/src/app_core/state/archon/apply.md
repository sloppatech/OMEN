## apply

**Syntax:**
```rs
pub fn apply(&mut self, event: &crate::app_core::events::AppEvent)
```

**Description:**
Processes `AppEvent` instances by dispatching system, domain, and UI events to update the application state (e.g., session history, loading indicators, model inventory, and UI focus). It ensures data consistency across the core engine while managing transient states like generation progress and tool call logs.

**Parameters:**
- `event` — A reference to an `AppEvent` enum variant representing system actions, domain updates, or UI interactions.

**Example:**
```rs
// Dispatching a session start event
let event = AppEvent::System(SystemEvent::SessionStarted("sess_123".to_string()));
archon_state.apply(&event);
assert_eq!(archon_state.active_session_id, Some("sess_123"));

// Handling an incoming message chunk during generation
let msg_chunk = DomainEvent::MessageChunk("Hello, world!".into());
archon_state.apply(&AppEvent::Domain(msg_chunk));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [is_none](is_none.md)
<!-- OMEN:SEE_ALSO:END -->
