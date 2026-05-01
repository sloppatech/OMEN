## replace_symbols

**Syntax:**
```rs
async fn replace_symbols(&self, file_path: &str, symbols: Vec<SymbolNode>) -> anyhow::Result<()>
```

**Description:**
Asynchronously clears existing symbol entries for a specific file and inserts the provided list of `SymbolNode` records into the `graph_symbols` table. This ensures the database state is updated to reflect the current symbol definitions for the given file path.

**Parameters:**
- `file_path` — The path string used to identify which symbols to clear and where to insert new ones.
- `symbols` — A vector of `SymbolNode` structs containing metadata (name, kind, line ranges, signature) to be inserted.

**Returns:**
`anyhow::Result<()>` indicating success or failure of the database transaction.

**Example:**
```rs
// Usage within an async context
let nodes = vec![/* SymbolNode data */];
ctx.replace_symbols("/path/to/file.rs", nodes).await?;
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
