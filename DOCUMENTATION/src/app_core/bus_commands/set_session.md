## set_session

**Syntax:**
```rs
pub fn set_session(&self, session: Arc<TokioMutex<Session>>)
```

**Description:**
Sets the current session for the bus command handler by storing an `Arc`-wrapped and mutex-protected `Session` instance within the internal state. This method executes asynchronously on the thread's runtime handle to ensure safe concurrent access.

**Parameters:**
- `session` — An `Arc<TokioMutex<Session>>` representing the new session to be associated with this command handler.

**Returns:**
None (void function).

**Example:**
```rs
// Assuming 'bus' is an instance of the type containing set_session and 'my_session' is a valid Session Arc
let my_session: Arc<TokioMutex<Session>> = Arc::new(TokioMutex::new(Session::new()));
bus.set_session(my_session);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_llm_model](set_llm_model.md)
- [set_session_async](set_session_async.md)
<!-- OMEN:SEE_ALSO:END -->
