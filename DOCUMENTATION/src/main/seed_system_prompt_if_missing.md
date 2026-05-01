[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## seed_system_prompt_if_missing

**Syntax:**
```rs
fn seed_system_prompt_if_missing(path: &std::path::Path) -> Result<(), Box<dyn Error>>
```

**Description:**
Checks if the file at the specified path exists; if not, it creates the file and writes a default system prompt into it. Returns an error if file operations fail.

**Parameters:**
- `path` — A reference to the filesystem path where the system prompt file should be created or verified.

**Returns:**
`Ok(())` on success, or a `Result` containing an error if the file cannot be written.

**Example:**
```rs
let config_path = std::path::Path::new("./config/system_prompt.txt");
seed_system_prompt_if_missing(config_path)?;
// The file is guaranteed to exist after this call unless an error occurred.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_system_prompt](default_system_prompt.md)
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [default_document_module_snippet](default_document_module_snippet.md)
<!-- OMEN:SEE_ALSO:END -->
