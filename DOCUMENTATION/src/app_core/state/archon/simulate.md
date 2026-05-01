## simulate

**Syntax:**
```rs
pub fn simulate(&self, command: &AgentCommand) -> StateDiff;
```

**Description:**
Computes a `StateDiff` based on the provided `AgentCommand`, determining which state flags (such as loading status or session state) should change in response to the action.

**Parameters:**
- `command` — The specific agent command triggering the state simulation (e.g., LoadModel, CreateSession).

**Returns:**
A `StateDiff` struct containing optional updates for properties like `model_name`, `is_loading`, `session_started`, and `is_generating`.

**Example:**
```rs
// Simulating a model load
let diff = archon.simulate(&AgentCommand::LoadModel { model_id: "llama-3", .. });
// Result: is_loading set to true, session_started remains false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [StateDiff](StateDiff.md)
- [none](none.md)
- [is_none](is_none.md)
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
<!-- OMEN:SEE_ALSO:END -->
