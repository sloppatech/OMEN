## postgres_set_session_last_scp

**Syntax:**
```rs
async fn postgres_set_session_last_scp(
    client: &tokio_postgres::Client,
    schema: &str,
    r: &SessionLastScp,
) -> anyhow::Result<()>;
```

**Description:**
Asynchronously inserts or updates the last SCP session data for a specific session ID in the designated database schema. It handles timestamp normalization, defaulting to the current UTC time if parsing fails, and utilizes an `INSERT ... ON CONFLICT` statement to ensure idempotent updates.

**Parameters:**
- `client` — A reference to the active Tokio PostgreSQL client connection used for executing the query.
- `schema` — The name of the database schema containing the `session_last_scp` table.
- `r` — A reference to a `SessionLastScp` struct containing the session metadata (ID, hash, representation, file counts, etc.).

**Returns:**
This function returns an empty result (`Ok(())`) upon successful execution or an error wrapped in `anyhow::Result` if the query fails.

**Example:**
```rs
// Usage within an async context
let _ = postgres_set_session_last_scp(&client, "public", &session_data).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastScp](SessionLastScp.md)
- [ScpArtifact](ScpArtifact.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
- [sqlite_init](sqlite_init.md)
<!-- OMEN:SEE_ALSO:END -->
