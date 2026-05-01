## init

**Syntax:**
```rs
async fn init(&self) -> anyhow::Result<()>;
```

**Description:**
Initializes the PostgreSQL database schema by creating required tables and indexes if they do not exist.

**Returns:**
Returns `Ok(())` on successful schema creation, or an error describing the failure of any SQL operations.

**Example:**
```rs
// Initialize the graph store schema
store.init().await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tbl](tbl.md)
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
