## postgres_get_session_last_scp

**Syntax:**
```rs
async fn postgres_get_session_last_scp(
    client: &tokio_postgres::Client,
    schema: &str,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastScp>>
```

**Description:**
Executes an asynchronous query to retrieve the most recent SCP (Secure Copy Protocol) metadata associated with a specific session ID from the `session_last_scp` table. Returns an optional result containing the session details if found, or `None` if no matching record exists.

**Parameters:**
- `client` — A reference to the active Tokio PostgreSQL client used for database execution.
- `schema` — The name of the database schema where the `session_last_scp` table is located.
- `session_id` — The unique identifier string of the session to query.

**Returns:**
An asynchronous result containing an optional `SessionLastScp` struct, or an error if the query fails. If the record exists, the struct includes fields for `scp_hash`, `updated_at_rfc3339`, `representation`, `file_count`, `supplement_blocks`, and `plan_json`.

**Example:**
```rs
let result = postgres_get_session_last_scp(&db_client, "inventory", session_id).await?;
if let Some(data) = result {
    println!("Latest SCP hash: {}", data.scp_hash);
} else {
    eprintln!("No SCP record found for session");
}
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
