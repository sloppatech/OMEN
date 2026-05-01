## main

**Syntax:**
```rs
async fn main() -> Result<(), Box<dyn Error>>
```

**Description:**
Initializes the Archon architecture (event bus, LLM provider, storage, and tool registry) and launches a TUI event loop that processes user input and system events. It handles configuration seeding, connection retries, and terminal management before gracefully cleaning up on exit.

**Parameters:**
None.

**Returns:**
A `Result` indicating success or failure of the application lifecycle (e.g., initialization errors, file I/O failures).

**Example:**
```rs
// Minimal invocation example within a Rust project:
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    app_core::app::main().await?;
    Ok(())
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [seed_system_prompt_if_missing](seed_system_prompt_if_missing.md)
- [default_document_module_snippet](default_document_module_snippet.md)
<!-- OMEN:SEE_ALSO:END -->
