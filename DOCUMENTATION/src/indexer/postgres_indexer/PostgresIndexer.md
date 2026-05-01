## PostgresIndexer

**Syntax:**
```rs
pub struct PostgresIndexer {
    client: Arc<Client>,
    schema: String,
    artifact_id: String,
    state: Arc<std::sync::Mutex<Option<IndexState>>>,
}
```

**Description:**
Represents a thread-safe PostgreSQL indexer responsible for managing indexing operations within a specific database schema. It encapsulates the connection client, target schema name, unique artifact identifier, and a mutable state holder protected by a mutex.

**Parameters:**
- `client` — Shared Arc-wrapped reference to the Postgres database client.
- `schema` — The database schema where indexing operations are performed.
- `artifact_id` — Unique identifier for the specific artifact being indexed.
- `state` — Thread-safe container for the optional current index state.

**Returns:**
N/A (Struct definition).

**Example:**
```rs
let indexer = PostgresIndexer {
    client: Arc::new(client),
    schema: "public".to_string(),
    artifact_id: "artifact_123".to_string(),
    state: Arc::new(Mutex::new(None)),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [client](client.md)
- [connect](connect.md)
- [scan_files](scan_files.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
- [search_symbol](search_symbol.md)
- [generate_repo_map](generate_repo_map.md)
- [is_indexed](is_indexed.md)
<!-- OMEN:SEE_ALSO:END -->
