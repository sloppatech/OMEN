## logs_dir

**Syntax:**
```rs
pub fn logs_dir() -> Result<PathBuf>
```

**Description:**
Returns the path to the application's logs directory within the user configuration folder by joining "logs" to the base config path.

**Returns:**
A `Result` containing a `PathBuf` pointing to the logs directory, or an error if the base configuration location cannot be determined.

**Example:**
```rs
let log_dir = logs_dir()?;
// Use log_dir for writing application logs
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
