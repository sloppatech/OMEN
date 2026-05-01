## SqliteGraphStore

**Syntax:**
```rs
pub struct SqliteGraphStore {
    conn: Arc<Mutex<Connection>>,
}
```

**Description:**
Represents a graph store implementation backed by an SQLite database. It manages the underlying database connection using thread-safe reference counting and mutex synchronization.

**Parameters:**
None (Struct definition only).

**Example:**
```rs
let store = SqliteGraphStore {
    conn: Arc::new(Mutex::new(Connection::open("graph.db")?)),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [cols_to_node](cols_to_node.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
