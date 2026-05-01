## set_session_on_arc

**Syntax:**
```rs
pub fn set_session_on_arc(arc_bus: &Arc<CommandBus>, session: Arc<TokioMutex<Session>>)
```

**Description:**
Sets the current session on a thread-safe CommandBus instance wrapped in an Arc.

**Parameters:**
- `arc_bus` — A reference to the shared CommandBus instance.
- `session` — An Arc-wrapped TokioMutex-protected Session object.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [set_session](set_session.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
