## get_session_last_scp_from_config

**Syntax:**
```rs
pub async fn get_session_last_scp_from_config(
    config: &Config,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastScp>>
```

**Description:**
Asynchronously retrieves the last known SCP (Secure Copy Protocol) record for a specific session ID by delegating to the configured storage backend. It supports both SQLite and PostgreSQL backends transparently based on the configuration.

**Parameters:**
- `config` — A reference to the application configuration containing storage settings and connection parameters.
- `session_id` — The unique identifier string of the session for which the last SCP record is requested.

**Returns:**
A result containing an optional `SessionLastScp` value if a record exists, or `None` otherwise; returns an error if database access fails.

**Example:**
```rs
// Retrieve the last SCP entry for a specific session
let config = load_config()?;
match get_session_last_scp_from_config(&config, "sess_12345").await {
    Ok(Some(scp)) => println!("Last SCP: {}", scp.resource_id),
    Ok(None) => println!("No SCP records found for this session."),
    Err(e) => eprintln!("Database error: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastScp](SessionLastScp.md)
- [sqlite_get_session_last_scp](sqlite_get_session_last_scp.md)
- [postgres_init](postgres_init.md)
- [postgres_get_session_last_scp](postgres_get_session_last_scp.md)
- [ScpArtifact](ScpArtifact.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
