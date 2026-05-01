## new

**Syntax:**
```rs
pub fn new(client: tokio_postgres::Client, schema: String) -> Self
```

**Description:**
Creates a new instance of the Repomap struct by initializing it with a database client and a target schema name.

**Parameters:**
- `client` — The active Tokio PostgreSQL client connection used for querying the repository map.
- `schema` — The database schema string where the mapping tables are located.

**Example:**
```rs
let repomap = Repomap::new(client, "public".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
- [build_references](build_references.md)
<!-- OMEN:SEE_ALSO:END -->
