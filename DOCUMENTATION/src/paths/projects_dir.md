## projects_dir

**Syntax:**
```rs
pub fn projects_dir() -> Result<PathBuf>
```

**Description:**
Returns the path to the projects directory located within the user's application configuration folder.

**Returns:**
A `Result` containing a `PathBuf` pointing to the projects directory on success, or an error if the base configuration path cannot be determined.

**Example:**
```rs
let proj_path = projects_dir()?;
println!("Projects: {}", proj_path.display());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_dir](config_dir.md)
- [config_file](config_file.md)
- [themes_dir](themes_dir.md)
- [local_db_file](local_db_file.md)
- [sqlite_storage_db_path](sqlite_storage_db_path.md)
- [docs_db_file](docs_db_file.md)
- [fnv1a64_hex](fnv1a64_hex.md)
- [project_id_for_cwd](project_id_for_cwd.md)
<!-- OMEN:SEE_ALSO:END -->
