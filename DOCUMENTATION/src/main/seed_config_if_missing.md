## seed_config_if_missing

**Syntax:**
```rs
fn seed_config_if_missing(config_path: &Path) -> Result<(), Box<dyn Error>>
```

**Description:**
Ensures a configuration file exists at the specified path by copying from local dev config or creating defaults if missing.

**Parameters:**
- `config_path` — The destination path where the configuration should be seeded.

**Returns:**
Result indicating success; returns an error if file operations fail.

**Example:**
```rs
seed_config_if_missing(&Path::new("omen.yaml"))?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [default_document_module_snippet](default_document_module_snippet.md)
- [seed_system_prompt_if_missing](seed_system_prompt_if_missing.md)
<!-- OMEN:SEE_ALSO:END -->
