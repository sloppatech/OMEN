## postgres_upsert_artifact

**Syntax:**
```rs
async fn postgres_upsert_artifact(client: &tokio_postgres::Client, schema: &str, a: &ScpArtifact) -> anyhow::Result<()>
```

**Description:**
Executes an UPSERT operation to insert or update artifact records in the specified PostgreSQL schema. Handles timestamp normalization and conflict resolution on the `hash` field.

**Parameters:**
- `client` — Active Tokio-Postgres client connection handle for executing queries.
- `schema` — Target database schema name containing the scp_artifacts table.
- `a` — Reference to ScpArtifact struct containing record data and metadata.

**Returns:**
Result indicating success or failure of the UPSERT operation.

**Example:**
```rs
postgres_upsert_artifact(&db_client, "public", &artifact).await?;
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
