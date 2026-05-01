## append_debug_log

**Syntax:**
```rs
fn append_debug_log(app: &mut App, level: &str, tag: &str, msg: &str)
```

**Description:**
Appends a structured log message to the application's debug state based on the specified severity level. The function automatically formats the prefix (e.g., `[ERROR]`, `[WARN]`).

**Parameters:**
- `app` — A mutable reference to the application structure where the log will be stored.
- `level` — The severity level of the message ("error", "warn", "info", or any other string for debug).
- `tag` — A label identifying the component or module generating the log.
- `msg` — The actual content of the message to be logged.

**Example:**
```rs
append_debug_log(&mut my_app, "error", "Network", "Failed to connect to database.");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [collect_input_key_burst](collect_input_key_burst.md)
- [process_terminal_event](process_terminal_event.md)
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
<!-- OMEN:SEE_ALSO:END -->
