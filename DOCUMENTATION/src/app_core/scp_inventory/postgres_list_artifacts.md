## postgres_list_artifacts

**Syntax:**
```rs
async fn postgres_list_artifacts(
    client: &tokio_postgres::Client,
    schema: &str,
    limit: usize,
) -> anyhow::Result<Vec<ScpArtifact>>
```

**Description:**
Retrieves a list of SCP artifacts from the specified database schema, ordered by generation time. The function automatically clamps the requested `limit` between 1 and 500 to ensure valid query parameters.

**Parameters:**
- `client` — The active Tokio PostgreSQL client connection used for executing queries.
- `schema` — The name of the database schema containing the `scp_artifacts` table.
- `limit` — The maximum number of rows to return (clamped internally between 1 and 500).

**Returns:**
A vector of `ScpArtifact` objects containing artifact details such as hash, source path, generation timestamp, and token estimates on success; otherwise returns an error via `anyhow`.

**Example:**
```rs
let artifacts = postgres_list_artifacts(&client, "inventory", 100).await?;
for art in &artifacts {
    println!("Artifact: {}", art.hash);
}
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
- [sqlite_init](sqlite_init.md)
<!-- OMEN:SEE_ALSO:END -->
