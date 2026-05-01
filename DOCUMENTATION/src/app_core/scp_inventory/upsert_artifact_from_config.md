## upsert_artifact_from_config

**Syntax:**
```rs
pub async fn upsert_artifact_from_config(config: &Config, artifact: &ScpArtifact) -> anyhow::Result<()>
```

**Description:**
Asynchronously persists or updates an `ScpArtifact` based on the storage backend defined in the configuration. It delegates the operation to SQLite or PostgreSQL depending on the `StorageBackend` variant found in the config.

**Parameters:**
- `config` — A reference to the application `Config` containing settings and the selected storage backend type.
- `artifact` — A reference to the `ScpArtifact` instance to be upserted into the database.

**Returns:**
An `anyhow::Result<()>`. Returns `Ok(())` on successful persistence or updates; otherwise, returns an error describing the failure.

**Example:**
```rs
// Usage within a tokio runtime context
let config = load_config().await?;
let artifact = get_artifact_from_source()?;

upsert_artifact_from_config(&config, &artifact).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [sqlite_upsert_artifact](sqlite_upsert_artifact.md)
- [postgres_init](postgres_init.md)
- [postgres_upsert_artifact](postgres_upsert_artifact.md)
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
