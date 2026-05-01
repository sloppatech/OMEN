## get_file_symbols

**Syntax:**
```rs
async fn get_file_symbols(&self, file_path: &str) -> anyhow::Result<Vec<SymbolNode>>
```

**Description:**
Retrieves a list of symbol nodes for a specific source file from the PostgreSQL graph store. The query filters by file path and orders results by line number.

**Parameters:**
- `file_path` — The string path identifying the source file to query for symbols.

**Returns:**
A vector of `SymbolNode` objects containing metadata such as name, kind, line range, and signature. Wrapped in an `anyhow::Result` to handle potential database errors.

**Example:**
```rs
let symbols = store.get_file_symbols("/src/main.rs").await?;
for symbol in symbols {
    println!("{} at {}", symbol.name, symbol.line);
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
