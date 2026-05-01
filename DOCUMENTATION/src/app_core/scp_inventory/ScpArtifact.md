## ScpArtifact

**Syntax:**
```rs
pub struct ScpArtifact {
    pub hash: String,
    pub representation: String,
    pub output_path: String,
    pub generated_at_rfc3339: String,
    pub item_count: i64,
    pub total_tokens_est: Option<i64>,
    pub source: String,
}
```

**Description:**
Represents a processed artifact in the SCP inventory system, containing metadata such as content hashes, paths, and generation statistics. It tracks the origin of the item via the `source` field and includes optional token estimation data.

**Parameters:**
- `hash` — Unique identifier for the artifact's content integrity.
- `representation` — A string describing the artifact's format or type.
- `output_path` — The file system path where the artifact is stored.
- `generated_at_rfc3339` — Timestamp of creation in RFC 3339 format.
- `item_count` — Total number of items contained within this artifact.
- `total_tokens_est` — Estimated total token count (optional).
- `source` — Origin of the artifact: "context_pipeline", "tool_call", or "cli".

**Returns:**
N/A (Struct definition only)

**Example:**
```rs
let artifact = ScpArtifact {
    hash: "a1b2c3d4".to_string(),
    representation: "JSON Output".to_string(),
    output_path: "/tmp/artifacts/log.json".to_string(),
    generated_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
    item_count: 5,
    total_tokens_est: Some(120),
    source: "context_pipeline".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
- [sqlite_init](sqlite_init.md)
- [sqlite_upsert_artifact](sqlite_upsert_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
