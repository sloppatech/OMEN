## node_to_cols

**Syntax:**
```rs
fn node_to_cols(n: &NodeRef) -> (String, String, i64);
```

**Description:**
Converts a `NodeRef` into its constituent column data for storage or display. It extracts the file path, symbol name, and line number based on whether the node represents a file or a specific symbol location.

**Parameters:**
- `n` — A reference to the `NodeRef` containing either a file path or symbol details.

**Returns:**
A tuple containing:
1. The file path (`String`).
2. The symbol name (empty string if the node is a file) (`String`).
3. The line number (0 for files, actual line for symbols) (`i64`).

**Example:**
```rs
// For a File node: ("src/main.rs", "", 0)
// For a Symbol node: ("src/utils.rs", "parse_input", 42)
let result = node_to_cols(&node_ref);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
