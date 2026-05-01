## project_id_for_cwd

**Syntax:**
```rs
pub fn project_id_for_cwd() -> Result<String>
```

**Description:**
Computes a unique hexadecimal identifier for the current working directory by hashing its canonicalized path. This function serves as the primary mechanism to generate stable project IDs based on the filesystem location.

**Returns:**
A `String` containing a 64-bit FNV-1a hash of the absolute path, wrapped in a `Result`. If the current directory cannot be determined or accessed during canonicalization, it defaults to the current directory (".").

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fnv1a64_hex](fnv1a64_hex.md)
- [config_dir](config_dir.md)
- [config_file](config_file.md)
- [themes_dir](themes_dir.md)
- [local_db_file](local_db_file.md)
- [sqlite_storage_db_path](sqlite_storage_db_path.md)
- [docs_db_file](docs_db_file.md)
- [projects_dir](projects_dir.md)
<!-- OMEN:SEE_ALSO:END -->
