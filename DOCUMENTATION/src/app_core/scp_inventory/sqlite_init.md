## sqlite_init

**Syntax:**
```rs
fn sqlite_init(conn: &rusqlite::Connection) -> anyhow::Result<()>
```

**Description:**
Initializes the database schema by creating the `scp_artifacts` and `session_last_scp` tables if they do not already exist. It also creates an index on the `generated_at` column of the artifacts table to optimize queries filtering by generation time.

**Parameters:**
- `conn` — A reference to an active SQLite connection (`rusqlite::Connection`) used to execute schema creation commands.

**Returns:**
- `Ok(())` if all tables and indexes are successfully created or verified as existing, otherwise returns an `anyhow::Error`.

**Example:**
```rs
// Assuming 'conn' is a valid rusqlite::Connection instance established previously:
sqlite_init(&conn)?; // Initializes the database schema for SCP inventory tracking
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
- [sqlite_upsert_artifact](sqlite_upsert_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
