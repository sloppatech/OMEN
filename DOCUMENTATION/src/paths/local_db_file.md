## local_db_file

**Syntax:**
```rs
pub fn local_db_file() -> Result<PathBuf>
```

**Description:**
Returns the file path for the local database within the application's configuration directory.

**Returns:**
A `PathBuf` pointing to "omen.db" inside the config folder, or an error if the base config location cannot be determined.

**Example:**
```rs
let db_path = local_db_file()?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_dir](config_dir.md)
- [config_file](config_file.md)
- [themes_dir](themes_dir.md)
- [sqlite_storage_db_path](sqlite_storage_db_path.md)
- [docs_db_file](docs_db_file.md)
- [projects_dir](projects_dir.md)
- [fnv1a64_hex](fnv1a64_hex.md)
- [project_id_for_cwd](project_id_for_cwd.md)
<!-- OMEN:SEE_ALSO:END -->
