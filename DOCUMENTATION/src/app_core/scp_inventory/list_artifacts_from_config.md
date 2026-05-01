## list_artifacts_from_config

**Syntax:**
```rs
pub async fn list_artifacts_from_config(config: &Config, limit: usize) -> anyhow::Result<Vec<ScpArtifact>>
```

**Description:**
Retrieves a list of artifacts from the configured storage backend (SQLite or PostgreSQL). The function automatically clamps the requested `limit` to a range between 1 and 500.

**Parameters:**
- `config` — A reference to the application configuration containing storage settings.
- `limit` — The maximum number of artifacts to retrieve; will be constrained to [1, 500].

**Returns:**
An asynchronous result containing a vector of `ScpArtifact` objects matching the criteria, or an error if connection or retrieval fails.

**Example:**
```rs
let artifacts = list_artifacts_from_config(&app_config, 100).await?;
println!("Found {} artifacts", artifacts.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [sqlite_list_artifacts](sqlite_list_artifacts.md)
- [postgres_init](postgres_init.md)
- [postgres_list_artifacts](postgres_list_artifacts.md)
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
