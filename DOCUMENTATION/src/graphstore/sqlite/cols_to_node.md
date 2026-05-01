## cols_to_node

**Syntax:**
```rs
fn cols_to_node(file: &str, name: &str, line: i64, kind: Option<&str>) -> NodeRef
```

**Description:**
Constructs a `NodeRef` representing either a file or a symbol within that file based on the provided parameters. If both `name` is empty and `line` is zero, it returns a file node; otherwise, it returns a symbol node with the specified metadata.

**Parameters:**
- `file` — The path to the source file as a string slice.
- `name` — The name of the symbol (empty for file nodes).
- `line` — The line number where the element is located.
- `kind` — An optional type or category of the symbol; defaults to "unknown" if not provided.

**Returns:**
A `NodeRef` enum variant, either `File` containing the path or `Symbol` containing file, name, line, and kind details.

**Example:**
```rs
// Creates a symbol node for a function named 'main' at line 5 in 'src/main.rs'
let symbol = cols_to_node("src/main.rs", "main", 5, Some("function"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
