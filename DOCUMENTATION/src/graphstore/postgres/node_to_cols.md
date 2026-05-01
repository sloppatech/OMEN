## node_to_cols

**Syntax:**
```rs
fn node_to_cols(n: &NodeRef) -> (String, String, i64);
```

**Description:**
Converts a `NodeRef` variant into its constituent parts formatted as file path, symbol name, and line number. Returns default empty values for file nodes that do not contain symbol information.

**Parameters:**
- `n` — A reference to the `NodeRef` enum to be converted.

**Returns:**
A tuple containing:
1. The file path (String).
2. The symbol name (String), or an empty string if the node is a File variant.
3. The line number (i64), or 0 if the node is a File variant.

**Example:**
```rs
let result = node_to_cols(&NodeRef::Symbol { file: "src/main.rs".into(), name: "main".into(), line: 10, .. });
// Result: ("src/main.rs", "main", 10)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [tbl](tbl.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
