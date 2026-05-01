[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## make_session

**Syntax:**
```rs
fn make_session() -> Arc<TokioMutex<Session>>
```

**Description:**
Creates and returns a new `Arc`-wrapped, thread-safe `TokioMutex` guarding a `Session` instance configured for testing. The session is initialized with default configuration, an OpenAI-compatible client, system prompt handling, and a tool registry.

**Returns:**
An `Arc<TokioMutex<Session>>` providing shared, asynchronous access to the newly created session.

**Example:**
```rs
// Usage in tests or integration code
let session_guard = make_session();
async {
    let mut session = session_guard.lock().await;
    // Perform operations on the session...
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [MockLlm](MockLlm.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
