## make_session

**Syntax:**
```rs
fn make_session(cfg: &Config) -> Arc<tokio::sync::Mutex<crate::agent::session::Session>>
```

**Description:**
Initializes and constructs a new, thread-safe instance of the agent session using application configuration. This function encapsulates all necessary components like LLM clients and tool registries into the resulting session object.

**Parameters:**
- `cfg` — A reference to the primary application configuration (`Config`) needed for initializing the underlying services (e.g., LLM API keys).

**Returns:**
An `Arc<tokio::sync::Mutex<Session>>`, providing shared, asynchronous access control over the newly created session object.

**Example:**
```rs
let cfg = load_config();
let session: Arc<tokio::sync::Mutex<crate::agent::session::Session>> = make_session(&cfg);
// Use session for subsequent agent interactions...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
