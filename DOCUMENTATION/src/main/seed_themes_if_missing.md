## seed_themes_if_missing

**Syntax:**
```rs
fn seed_themes_if_missing(themes_dir: &Path) -> Result<(), Box<dyn Error>>
```

**Description:**
Copies missing theme configuration files from the source directory into the specified themes directory if no files currently exist there. If the source directory cannot be discovered, the function completes successfully without copying anything.

**Parameters:**
- `themes_dir` — The target directory path where theme files should be copied if they are missing.

**Returns:**
- `Ok(())` on success or if the operation is skipped (e.g., themes already exist).
- `Err` if reading directories fails or filesystem errors occur during copying.

**Example:**
```rs
// Attempt to ensure theme files exist in /usr/share/myapp/themes/
seed_themes_if_missing(&Path::new("/usr/share/myapp/themes"))?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [default_document_module_snippet](default_document_module_snippet.md)
- [seed_system_prompt_if_missing](seed_system_prompt_if_missing.md)
<!-- OMEN:SEE_ALSO:END -->
