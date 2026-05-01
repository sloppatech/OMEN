## RepoMap

**Syntax:**
```rs
pub struct RepoMap {
    client: tokio_postgres::Client,
    schema: String,
}
```

**Description:**
Represents a connection wrapper for interacting with the repository metadata stored in a PostgreSQL database. It holds the active database client and the specific schema name used for queries.

**Parameters:**
- `client` — An asynchronous PostgreSQL client instance (`tokio_postgres::Client`) used to execute database operations.
- `schema` — A string identifier specifying the database schema where repository metadata is stored.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [new](new.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
- [build_references](build_references.md)
<!-- OMEN:SEE_ALSO:END -->
