## handle_generation_interrupt

**Syntax:**
```rs
async fn handle_generation_interrupt(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Checks if the current application state and input key correspond to a user request to interrupt an ongoing generation process. If valid, it triggers cancellation events and stops the generator.

**Parameters:**
- `app` — A mutable reference to the application state containing the generation status and registry.
- `key` — The `KeyEvent` received from the user to evaluate against the interruption trigger.

**Returns:**
Returns `true` if the interrupt was successfully handled (generation cancelled); returns `false` if no action was taken (e.g., not generating or wrong key).

**Example:**
```rs
// Simulating a user pressing Ctrl+C during generation
let is_interrupted = handle_generation_interrupt(&mut app, ctrl_c_event).await;
if is_interrupted {
    println!("Generation stopped.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
- [handle_host_input](handle_host_input.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
