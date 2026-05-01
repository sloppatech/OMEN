## postgres_init

**Syntax:**
```rs
async fn postgres_init(client: &tokio_postgres::Client, schema: &str) -> anyhow::Result<()>
```

**Description:**
Initializes the PostgreSQL database by creating a specific schema and two tables (`scp_artifacts` and `session_last_scp`) if they do not already exist. It also ensures the existence of an index on the `generated_at` column within the artifacts table for optimized querying.

**Parameters:**
- `client` — A reference to an active Tokio Postgres client used to execute database commands.
- `schema` — The name of the schema to create and manage; validated before execution.

**Returns:**
An `anyhow::Result<()>` indicating success or failure of the initialization process.

**Example:**
```rs
// Initialize the database structure for a specific schema
postgres_init(&client, "inventory_schema").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [validate_ident](validate_ident.md)
- [ScpArtifact](ScpArtifact.md)
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
