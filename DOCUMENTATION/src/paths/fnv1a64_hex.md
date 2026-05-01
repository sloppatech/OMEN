## fnv1a64_hex

**Syntax:**
```rs
fn fnv1a64_hex(s: &str) -> String;
```

**Description:**
Computes the 64-bit FNV-1a hash of a string and returns its hexadecimal representation. The function initializes with the standard FNV offset basis and applies the prime multiplication step for each byte in the input.

**Parameters:**
- `s` — The input string slice to be hashed.

**Returns:**
A formatted hexadecimal string (16 characters long) representing the resulting 64-bit hash value.

**Example:**
```rs
// Compute and display the FNV-1a hex hash of a test string
let result = fnv1a64_hex("Hello, World!");
println!("Hash: {}", result);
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
- [project_id_for_cwd](project_id_for_cwd.md)
<!-- OMEN:SEE_ALSO:END -->
