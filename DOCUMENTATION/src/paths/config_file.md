## config_file

**Syntax:**
```rs
pub fn config_file() -> Result<PathBuf>
```

**Description:**
Returns the absolute path to the Omen configuration file (`omen.yaml`) within the user's default configuration directory.

**Returns:**
A `Result` containing a `PathBuf` on success, or an error if the system-specific configuration directory cannot be determined.

**Example:**
```rs
let config_path = config_file()?;
println!("Configuration located at: {}", config_path.display());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_dir](config_dir.md)
- [themes_dir](themes_dir.md)
- [local_db_file](local_db_file.md)
- [sqlite_storage_db_path](sqlite_storage_db_path.md)
- [docs_db_file](docs_db_file.md)
- [projects_dir](projects_dir.md)
- [fnv1a64_hex](fnv1a64_hex.md)
- [project_id_for_cwd](project_id_for_cwd.md)
<!-- OMEN:SEE_ALSO:END -->
