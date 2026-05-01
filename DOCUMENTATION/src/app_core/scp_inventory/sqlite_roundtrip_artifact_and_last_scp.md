## sqlite_roundtrip_artifact_and_last_scp

**Syntax:**
```rs
fn sqlite_roundtrip_artifact_and_last_scp()
```

**Description:**
This function performs an integration test that verifies the persistence and retrieval of `ScpArtifact` records and `SessionLastScp` entries using a temporary SQLite database. It ensures data integrity by inserting sample records, querying them back, and asserting their values match the originals.

**Parameters:**
None

**Returns:**
N/A (This is a test function with no return value; it panics on assertion failure).

**Example:**
```rs
// Minimal usage example: run as part of the test suite
#[test]
fn test_roundtrip() {
    sqlite_roundtrip_artifact_and_last_scp();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [SessionLastScp](SessionLastScp.md)
- [sqlite_upsert_artifact](sqlite_upsert_artifact.md)
- [sqlite_set_session_last_scp](sqlite_set_session_last_scp.md)
- [sqlite_get_session_last_scp](sqlite_get_session_last_scp.md)
- [sqlite_list_artifacts](sqlite_list_artifacts.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
