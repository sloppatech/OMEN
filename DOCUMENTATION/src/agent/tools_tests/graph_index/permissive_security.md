## permissive_security

**Syntax:**
```rs
fn permissive_security() -> SecurityConfig
```

**Description:**
Creates and returns a default security configuration with working directory restrictions disabled, typically used for testing environments where broader file access is necessary.

**Returns:**
A `SecurityConfig` instance initialized with `restrict_to_cwd` set to false.

**Example:**
```rs
let config = permissive_security();
assert!(!config.restrict_to_cwd);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [graph_index_indexes_rust_files_into_sqlite_graphstore](graph_index_indexes_rust_files_into_sqlite_graphstore.md)
<!-- OMEN:SEE_ALSO:END -->
