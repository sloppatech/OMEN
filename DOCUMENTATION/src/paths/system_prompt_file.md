[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## system_prompt_file

**Syntax:**
```rs
pub fn system_prompt_file() -> Result<std::path::PathBuf>
```

**Description:**
Retrieves the file path for the system prompt configuration by joining the application's config directory with the filename "system_prompt.md".

**Returns:**
A `Result` containing a `PathBuf` pointing to the system prompt file location, or an error if the config directory cannot be determined.

**Example:**
```rs
// Usage example in a function context
match system_prompt_file() {
    Ok(path) => println!("System prompt located at: {}", path.display()),
    Err(e) => eprintln!("Failed to locate system prompt: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_dir](config_dir.md)
- [config_file](config_file.md)
- [themes_dir](themes_dir.md)
- [local_db_file](local_db_file.md)
- [sqlite_storage_db_path](sqlite_storage_db_path.md)
- [docs_db_file](docs_db_file.md)
- [projects_dir](projects_dir.md)
- [fnv1a64_hex](fnv1a64_hex.md)
<!-- OMEN:SEE_ALSO:END -->
