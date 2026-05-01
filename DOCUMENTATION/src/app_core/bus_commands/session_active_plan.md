## session_active_plan

**Syntax:**
```rs
pub async fn session_active_plan(&self) -> Result<SharedPlan, DomainError>
```

**Description:**
Retrieves the currently active plan associated with the session. Returns a cloned shared reference to the active plan if one exists, or an error if the session cannot be accessed.

**Returns:**
- `Result<SharedPlan, DomainError>` — A successful result containing the active `SharedPlan`, or a `DomainError` indicating why the retrieval failed.

**Example:**
```rs
// Retrieve the active plan from a bus instance
let active_plan = bus.session_active_plan().await?;
println!("Active plan ID: {}", active_plan.id);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
