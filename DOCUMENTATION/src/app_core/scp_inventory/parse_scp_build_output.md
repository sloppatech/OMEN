## parse_scp_build_output

**Syntax:**
```rs
pub fn parse_scp_build_output(output: &str) -> Option<(String, Option<String>, Option<i64>)>
```

**Description:**
Parses a string containing SCP build logs to extract the build hash, save path, and item count. Returns `None` if no valid hash is found; otherwise returns a tuple containing the required hash and optional path/item data.

**Parameters:**
- `output` — A string slice containing the expected log lines (e.g., "SCP built: <hash>", "Saved to: <path>", "Items: <n>").

**Returns:**
An `Option` wrapping a tuple `(String, Option<String>, Option<i64>)`. The first element is the build hash. The second is the save path if found. The third is the item count if parsed successfully. Returns `None` if no "SCP built:" line with content is present.

**Example:**
```rs
let log = "SCP built: a1b2c3\nSaved to: /tmp/scp.obj\nItems: 5";
if let Some((hash, path, count)) = parse_scp_build_output(log) {
    println!("Hash: {}, Path: {:?}, Count: {:?}", hash, path, count);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [SessionLastScp](SessionLastScp.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
- [sqlite_init](sqlite_init.md)
- [sqlite_upsert_artifact](sqlite_upsert_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
