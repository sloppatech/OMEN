## make_session

**Syntax:**
```rs
fn make_session(cfg: &Config) -> Arc<tokio::sync::Mutex<crate::agent::session::Session>>
```

**Description:**
Initializes and returns a new, mutex-protected `Session` object using the provided configuration settings. This function sets up all necessary internal components, including tool registries and LLM clients.

**Parameters:**
- `cfg` — A reference to the application configuration (`Config`) containing necessary credentials and settings for services like the LLM provider.

**Returns:**
An `Arc<tokio::sync::Mutex<Session>>`, providing thread-safe access to the newly created session state.

**Example:**
```rs
let config = load_application_config(); // Assume Config is loaded
let session_mutex = make_session(&config);

// Use async/await to interact with the protected session object
let mut session = session_mutex.lock().await;
// ... perform actions using 'session'
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
