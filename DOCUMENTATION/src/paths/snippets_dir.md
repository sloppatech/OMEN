## snippets_dir

**Syntax:**
```rs
pub fn snippets_dir() -> Result<PathBuf>
```

**Description:**
Returns the full path to the directory where user-defined snippets are stored, located within the application's configuration folder.

**Returns:**
A `Result` containing a `PathBuf` representing the target directory, or an error if the config directory cannot be determined.

**Example:**
```rs
let snippets_path = snippets_dir()?;
println!("Snippets: {}", snippets_path.display());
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
