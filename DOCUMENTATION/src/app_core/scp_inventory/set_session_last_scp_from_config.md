## set_session_last_scp_from_config

**Syntax:**
```rs
pub async fn set_session_last_scp_from_config(
    config: &Config, 
    record: &SessionLastScp
) -> anyhow::Result<()>
```

**Description:**
Asynchronously persists the last SCP session details to a storage backend defined in the configuration. It routes the operation between SQLite and PostgreSQL implementations based on `config.storage.backend`.

**Parameters:**
- `config` — A reference to the application `Config`, used to determine the storage backend type and retrieve necessary connection paths or parameters.
- `record` — A reference to a `SessionLastScp` struct containing the session data to be stored; this is cloned before being passed to blocking tasks for file-based storage.

**Returns:**
An empty result (`Ok(())`) indicating success, or an error if the database connection fails or the write operation encounters an issue.

**Example:**
```rs
let config = Config::load()?;
let session_data = SessionLastScp { /* ... */ };

set_session_last_scp_from_config(&config, &session_data).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastScp](SessionLastScp.md)
- [sqlite_set_session_last_scp](sqlite_set_session_last_scp.md)
- [postgres_init](postgres_init.md)
- [postgres_set_session_last_scp](postgres_set_session_last_scp.md)
- [ScpArtifact](ScpArtifact.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
