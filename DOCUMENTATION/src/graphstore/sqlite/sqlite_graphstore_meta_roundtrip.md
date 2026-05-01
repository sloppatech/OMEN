## sqlite_graphstore_meta_roundtrip

**Syntax:**
```rs
async fn sqlite_graphstore_meta_roundtrip()
```

**Description:**
A test function that verifies the round-trip integrity of metadata storage and retrieval within a `SqliteGraphStore`. It creates a temporary database, initializes it, sets a key-value pair, and asserts that the value can be retrieved correctly.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage example showing initialization and verification logic
let tmp = std::env::temp_dir().join(format!("omen_graph_meta_{}.db", uuid::Uuid::new_v4()));
let store = SqliteGraphStore::new(&tmp).unwrap();
store.init().await.unwrap();

store.set_meta("graph_index.omen_version", "0.1.0-test").await.unwrap();
assert_eq!(
    store.get_meta("graph_index.omen_version").await.unwrap(),
    Some("0.1.0-test".to_string())
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SqliteGraphStore](SqliteGraphStore.md)
- [new](new.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [upsert_file](upsert_file.md)
<!-- OMEN:SEE_ALSO:END -->
