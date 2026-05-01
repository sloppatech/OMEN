## update_config

**Syntax:**
```rs
pub async fn update_config(&self, cfg: Config)
```

**Description:**
Asynchronously updates the application's runtime configuration and applies security settings from the provided `Config` object to the internal security manager.

**Parameters:**
- `cfg` — The new `Config` instance containing updated settings for commands and security policies.

**Example:**
```rs
// Minimal usage example
let new_config = Config::default(); // or load from file
bus_commands.update_config(new_config).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
