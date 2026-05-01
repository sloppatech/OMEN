## sqlite_get_session_last_scp

**Syntax:**
```rs
pub fn sqlite_get_session_last_scp(
    db_path: &std::path::Path,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastScp>>
```

**Description:**
Retrieves the last known SCP (Storage Control Point) metadata for a specific session ID from the SQLite database. It initializes the connection and returns the complete record or `None` if no matching session exists.

**Parameters:**
- `db_path` — The file system path to the SQLite database file.
- `session_id` — The unique identifier of the session to query.

**Returns:**
An `anyhow::Result<Option<SessionLastScp>>`. On success, returns the `SessionLastScp` record if found, or `None` if no record exists for the given ID. Returns an error if database operations fail.

**Example:**
```rs
let result = sqlite_get_session_last_scp(&db_path, "session_123")?;
if let Some(scp) = result {
    println!("Last SCP hash: {}", scp.scp_hash);
} else {
    eprintln!("No session data found for 'session_123'");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastScp](SessionLastScp.md)
- [sqlite_init](sqlite_init.md)
- [ScpArtifact](ScpArtifact.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
