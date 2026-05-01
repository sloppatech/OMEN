## sqlite_list_artifacts

**Syntax:**
```rs
pub fn sqlite_list_artifacts(db_path: &std::path::Path, limit: usize) -> anyhow::Result<Vec<ScpArtifact>>
```

**Description:**
Opens a SQLite database connection and retrieves the most recent artifacts from the `scp_artifacts` table. The results are ordered by generation time descending and constrained by a maximum count limit.

**Parameters:**
- `db_path` — Path to the SQLite database file on disk.
- `limit` — Maximum number of artifact records to retrieve.

**Returns:**
A vector containing up to `limit` `ScpArtifact` instances, or an error if the database cannot be opened or queried.

**Example:**
```rs
let artifacts = sqlite_list_artifacts("/var/data/inventory.db", 10)?;
for artifact in artifacts {
    println!("Found: {}", artifact.hash);
}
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
