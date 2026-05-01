## plugins_dir

**Syntax:**
```rs
pub fn plugins_dir() -> Result<PathBuf>
```

**Description:**
Returns the path to the directory where plugins are stored by appending "plugins" to the application's configuration directory. The result is returned within a `Result` wrapper to handle potential file system errors.

**Example:**
```rs
let plugin_path = plugins_dir()?;
println!("Plugins located at: {}", plugin_path.display());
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
