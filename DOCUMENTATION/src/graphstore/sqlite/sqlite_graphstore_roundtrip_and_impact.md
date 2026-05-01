## sqlite_graphstore_roundtrip_and_impact

**Syntax:**
```rs
async fn sqlite_graphstore_roundtrip_and_impact()
```

**Description:**
Verifies that file nodes, symbols, and edges are correctly persisted in SQLite and retrieved during impact analysis. Ensures that symbol dependencies are accurately tracked across round-trip storage operations.

**Example:**
```rs
// Demonstrates graph store workflow validation
let tmp = std::env::temp_dir().join("omen_graph.db");
let store = SqliteGraphStore::new(&tmp).unwrap();
store.init().await.unwrap();
// ... insert file, symbols, and edges ...
let impact = store.impact_expand([...], 2, 50, 200).await.unwrap();
assert!(matches_symbol_in_impact(&impact, "b"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [init](init.md)
- [upsert_file](upsert_file.md)
- [replace_symbols](replace_symbols.md)
- [replace_edges](replace_edges.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
<!-- OMEN:SEE_ALSO:END -->
