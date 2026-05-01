## make_session

**Syntax:**
```rs
make_session(cfg: &Config) -> Arc<tokio::sync::Mutex<crate::agent::session::Session>>
```

**Description:**
Creates and initializes a new agent session object, encapsulating necessary dependencies like LLM clients, tool registries, and state trackers within a thread-safe mutex wrapper.

**Parameters:**
- `cfg` — The configuration struct containing application settings required for initializing the session (e.g., LLM credentials).

**Returns:**
A shared, asynchronous, mutable reference (`Arc<Mutex>`) to the newly created `Session` instance.

**Example:**
```rs
// Assuming 'config' is an initialized &Config
let session_mutex = make_session(&config);

// To use the session:
tokio::spawn(async move {
    let mut session = session_mutex.lock().await;
    // Use session methods here...
});
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
