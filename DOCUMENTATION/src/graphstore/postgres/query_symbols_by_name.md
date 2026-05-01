## query_symbols_by_name

**Syntax:**
```rs
async fn query_symbols_by_name(&self, name: &str, limit: usize) -> anyhow::Result<Vec<SymbolNode>>
```

**Description:**
Asynchronously queries the graph store for symbols matching a given name. It first attempts an exact match and falls back to a case-insensitive substring search if no results are found, clamping the result count between 1 and 200.

**Parameters:**
- `name` — The string representing the symbol name to search for.
- `limit` — The maximum number of rows to return; internally clamped to the range [1, 200].

**Returns:**
A vector of `SymbolNode` objects containing details such as file path, line numbers, and signature for matching symbols.

**Example:**
```rs
// Fetch up to 50 matches for "init" in the graph store
let nodes = store.query_symbols_by_name("init", 50).await?;
for node in nodes {
    println!("Found {} at {}:{}", node.name, node.file_path, node.line);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tbl](tbl.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
