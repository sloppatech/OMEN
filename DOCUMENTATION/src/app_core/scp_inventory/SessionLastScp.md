## SessionLastScp

**Syntax:**
```rs
pub struct SessionLastScp {
    session_id: String,
    scp_hash: String,
    updated_at_rfc3339: String,
    representation: String,
    file_count: i64,
    supplement_blocks: i64,
    plan_json: String,
}
```

**Description:**
Holds the summary state of a completed SCP inventory session. It aggregates metadata such as identifiers, counts, and the final plan representation.

**Parameters:**
- `session_id` — Unique identifier for the inventory session.
- `scp_hash` — Hash value representing the current SCP state.
- `updated_at_rfc3339` — Timestamp of the last update in RFC 3339 format.
- `representation` — String representation or description of the session result.
- `file_count` — Total number of files processed in the session.
- `supplement_blocks` — Number of supplement blocks associated with the session.
- `plan_json` — JSON string containing the final inventory plan.

**Example:**
```rs
let last_sc = SessionLastScp {
    session_id: "sess_123".to_string(),
    scp_hash: "abc123".to_string(),
    updated_at_rfc3339: "2023-10-01T12:00:00Z".to_string(),
    representation: "Complete".to_string(),
    file_count: 50,
    supplement_blocks: 2,
    plan_json: "{}".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
- [sqlite_init](sqlite_init.md)
- [sqlite_upsert_artifact](sqlite_upsert_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
