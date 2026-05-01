## handle_key

**Syntax:**
```rs
pub(super) async fn handle_key(app: &mut App, key: KeyEvent)
```

**Description:**
Routes incoming keyboard events through a priority chain of specialized handlers for overlays and input modes before falling back to global shortcuts. Each handler determines whether the key was consumed by returning true/awaiting completion.

**Parameters:**
- `app` — Mutable reference to the application state for event handling
- `key` — The KeyEvent representing a single keyboard input event

**Returns:**
None (void function). Key events are processed through handlers that return control when handled or continue to subsequent handlers.

**Example:**
```rs
// Called from main key loop with user keystrokes
handle_key(&mut app, key_event).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
- [handle_generation_interrupt](handle_generation_interrupt.md)
- [handle_host_input](handle_host_input.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
