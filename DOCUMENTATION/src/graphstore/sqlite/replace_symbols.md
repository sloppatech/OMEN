## replace_symbols

**Syntax:**
```rs
async fn replace_symbols(&self, file_path: &str, symbols: Vec<SymbolNode>) -> anyhow::Result<()>
```

**Description:**
Replaces all symbol definitions associated with a specific file path by first deleting existing entries and then inserting the new set of `SymbolNode` records into the database. This operation is performed within a transaction to ensure atomicity on a background thread.

**Parameters:**
- `file_path` — The string path identifying the file whose symbols are being replaced.
- `symbols` — A vector of `SymbolNode` structures containing the new symbol data (name, kind, line ranges, etc.) to be stored.

**Returns:**
Result indicating success or failure of the database update operation.

**Example:**
```rs
let nodes = vec![
    SymbolNode { name: "main", kind: 0, line: 10, end_line: 20, signature: "...".to_string(), file_path: "src/main.rs".to_string() }
];
replace_symbols("src/main.rs", nodes).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
