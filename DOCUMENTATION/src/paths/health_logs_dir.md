## health_logs_dir

**Syntax:**
```rs
pub fn health_logs_dir() -> Result<PathBuf>
```

**Description:**
Returns the path to the directory used for storing health log files, located within the application's configuration directory.

**Returns:**
A `PathBuf` representing the full file system path to the "health" subdirectory on success, or an error if the base configuration directory cannot be determined.

**Example:**
```rs
// Retrieve the health logs path and ensure it exists
let log_dir = health_logs_dir()?;
std::fs::create_dir_all(&log_dir)?;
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
