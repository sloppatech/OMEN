## set_session_async

**Syntax:**
```rs
pub async fn set_session_async(&self, session: Arc<TokioMutex<Session>>) {
    *self.session.lock().await = Some(session);
}
```

**Description:**
Asynchronously updates the internal session state by storing a new `Arc<TokioMutex<Session>>`. This method ensures thread-safe access to the session data using async locking.

**Parameters:**
- `session` — An Arc-wrapped, mutex-protected Session object to be stored in the current context.

**Example:**
```rs
// Minimal usage example within an async block
let new_session = Arc::new(TokioMutex::new(Session::default()));
bus.set_session_async(new_session).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
