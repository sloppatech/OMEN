## get_file_symbols

**Syntax:**
```rs
async fn get_file_symbols(&self, file_path: &str) -> anyhow::Result<Vec<SymbolNode>>
```

**Description:**
Retrieves a list of symbol definitions associated with a specific source file from the SQLite graph store. The operation executes within a blocking task to ensure database threads are not blocked by asynchronous I/O.

**Parameters:**
- `file_path` — The absolute or relative path to the source file for which symbols should be retrieved.

**Returns:**
A vector of `SymbolNode` objects containing symbol metadata (name, kind, line range, and signature), sorted by their starting line number.

**Example:**
```rs
let symbols = graph_store.get_file_symbols("src/main.rs").await?;
for node in &symbols {
    println!("Found {} at line {}", node.name, node.line);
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
