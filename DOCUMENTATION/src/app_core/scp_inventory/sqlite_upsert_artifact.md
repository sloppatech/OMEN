## sqlite_upsert_artifact

**Syntax:**
```rs
pub fn sqlite_upsert_artifact(db_path: &std::path::Path, a: &ScpArtifact) -> anyhow::Result<()>
```

**Description:**
Inserts an SCP artifact record into the SQLite database or updates it if a conflict occurs on the `hash` column. This function ensures that artifacts are synchronized based on their unique hash identifier.

**Parameters:**
- `db_path` — The file path to the SQLite database.
- `a` — A reference to the `ScpArtifact` struct containing data such as hash, representation, and metadata.

**Returns:**
An `anyhow::Result<()>` indicating success or failure of the database operation.

**Example:**
```rs
let artifact = ScpArtifact {
    hash: "abc123".to_string(),
    representation: "text".to_string(),
    output_path: "/tmp/file.txt".into(),
    generated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
    item_count: 5,
    total_tokens_est: 1024,
    source: "manual".into(),
};

sqlite_upsert_artifact(&PathBuf::from("inventory.db"), &artifact)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [sqlite_init](sqlite_init.md)
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
