## handle_refresh_models

**Syntax:**
```rs
pub(super) async fn handle_refresh_models(&self)
```

**Description:**
Asynchronously retrieves the latest model inventory from the LLM provider and broadcasts the updated state via the event bus. It also updates the system connection status based on the success of the retrieval.

**Parameters:**
- `&self` — Reference to the command handler instance containing the LLM client and event bus.

**Example:**
```rs
// Trigger a refresh within an async context
handler.handle_refresh_models().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_load_model](handle_load_model.md)
- [handle_unload_model](handle_unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
