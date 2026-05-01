## sqlite_set_session_last_scp

**Syntax:**
```rs
pub fn sqlite_set_session_last_scp(db_path: &std::path::Path, r: &SessionLastScp) -> anyhow::Result<()>
```

**Description:**
Stores or updates the last SCP state for a specific session ID in the SQLite database. It performs an upsert operation, inserting new records or updating existing ones based on the `session_id` conflict resolution policy.

**Parameters:**
- `db_path` — The file path to the SQLite database connection.
- `r` — A reference to the `SessionLastScp` structure containing session metadata (ID, hash, timestamp, representation, file count, supplement blocks, and plan JSON).

**Returns:**
A result indicating success or failure of the database write operation.

**Example:**
```rs
// Initialize a new session record in the database
let session_data = SessionLastScp {
    session_id: "sess_123",
    scp_hash: "abc123...",
    updated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
    representation: "full".to_string(),
    file_count: 5,
    supplement_blocks: vec![],
    plan_json: "{}",
};

sqlite_set_session_last_scp(&PathBuf::from("app.db"), &session_data)?;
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
