## discover_theme_source_dir

**Syntax:**
```rs
pub fn discover_theme_source_dir() -> Result<Option<PathBuf>>
```

**Description:**
Searches for a `themes` directory relative to the current working directory or the executable location. Returns the path if found, otherwise returns None.

**Returns:**
Ok(Some(PathBuf)) containing the absolute path to the themes directory if located; Ok(None) if no valid theme source is found.

**Example:**
```rs
if let Some(dir_path) = discover_theme_source_dir()? {
    println!("Using theme dir: {}", dir_path.display());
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
