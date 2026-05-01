## new

**Syntax:**
```rs
pub fn new(client: Client, schema: String) -> Self
```

**Description:**
Creates a new instance of the graph store wrapper with the provided database client and schema name. This constructor initializes all internal fields required for PostgreSQL operations.

**Parameters:**
- `client` — The active `Client` instance used to communicate with the PostgreSQL database.
- `schema` — A `String` specifying the target schema within the database.

**Returns:**
A new instance of the type containing the initialized client and schema fields.

**Example:**
```rs
let store = GraphStore::new(client, String::from("public"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresGraphStore](PostgresGraphStore.md)
- [tbl](tbl.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
