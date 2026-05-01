## PostgresGraphStore

**Syntax:**
```rs
pub struct PostgresGraphStore {
    client: Client,
    schema: String,
}
```

**Description:**
Represents a graph store implementation utilizing PostgreSQL for data persistence, encapsulating the database client connection and target schema name.

**Example:**
```rs
// Instantiation typically requires an associated constructor method not shown in this snippet
let store = PostgresGraphStore::new(client, "public".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [tbl](tbl.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
