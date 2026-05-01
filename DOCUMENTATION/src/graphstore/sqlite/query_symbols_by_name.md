## query_symbols_by_name

**Syntax:**
```rs
async fn query_symbols_by_name(&self, name: &str, limit: usize) -> anyhow::Result<Vec<SymbolNode>>
```

**Description:**
Performs a lookup for symbols matching the provided name within the graph store. It first attempts an exact match; if no results are found, it falls back to a substring (LIKE) search to support natural-language queries, ensuring deterministic ordering and respecting a maximum result count.

**Parameters:**
- `name` — The string identifier of the symbol to search for.
- `limit` — The maximum number of symbols to return; internally clamped between 1 and 200.

**Returns:**
A vector of matching `SymbolNode` objects containing details like file path, kind, line numbers, and signature. Returns an empty vector if no matches are found or on error.

**Example:**
```rs
// Find up to 50 symbols named "init"
let results = store.query_symbols_by_name("init", 50).await?;
for node in results {
    println!("Found {} at {}:{}", node.name, node.file_path, node.line);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [SqliteGraphStore](SqliteGraphStore.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
