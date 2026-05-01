## config_dir

**Syntax:**
```rs
pub fn config_dir() -> Result<PathBuf>
```

**Description:**
Determines the application-specific configuration directory path for the `omen` tool. It prioritizes the `XDG_CONFIG_HOME` environment variable if defined, falling back to the standard `~/.config/omen` location derived from the `HOME` variable.

**Returns:**
A `PathBuf` containing the resolved configuration directory path wrapped in a `Result`. Returns an error if the `HOME` environment variable is not set and no custom config home was provided.

**Example:**
```rs
// Usage within an application initialization sequence
let config_path = config_dir().map_err(|e| eprintln!("Failed to locate config: {}", e))?;
std::fs::create_dir_all(&config_path)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_file](config_file.md)
- [themes_dir](themes_dir.md)
- [local_db_file](local_db_file.md)
- [sqlite_storage_db_path](sqlite_storage_db_path.md)
- [docs_db_file](docs_db_file.md)
- [projects_dir](projects_dir.md)
- [fnv1a64_hex](fnv1a64_hex.md)
- [project_id_for_cwd](project_id_for_cwd.md)
<!-- OMEN:SEE_ALSO:END -->
