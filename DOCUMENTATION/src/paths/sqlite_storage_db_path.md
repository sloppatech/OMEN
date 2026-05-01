## sqlite_storage_db_path

**Syntax:**
```rs
pub fn sqlite_storage_db_path(config: &crate::config::Config) -> Result<PathBuf>
```

**Description:**
Resolves the absolute file system path for the SQLite database storage, supporting configuration overrides and migrating legacy `omen.db` files from the current directory if necessary.

**Parameters:**
- `config` — Reference to the application configuration object containing storage settings.

**Returns:**
The resolved path to the database file on success.

**Example:**
```rs
let db_path = sqlite_storage_db_path(&app_config)?;
// Open connection using db_path
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_dir](config_dir.md)
- [local_db_file](local_db_file.md)
- [config_file](config_file.md)
- [themes_dir](themes_dir.md)
- [docs_db_file](docs_db_file.md)
- [projects_dir](projects_dir.md)
- [fnv1a64_hex](fnv1a64_hex.md)
- [project_id_for_cwd](project_id_for_cwd.md)
<!-- OMEN:SEE_ALSO:END -->
