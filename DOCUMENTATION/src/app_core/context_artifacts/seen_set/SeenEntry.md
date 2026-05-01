## SeenEntry

**Syntax:**
```rs
pub struct SeenEntry {
    source: String,
    representation: CompressionMode,
    basis_hash: Option<String>,
    content_hash: String,
}
```

**Description:**
A data structure used to record detailed metadata about a specific artifact that has been previously processed or encountered. It tracks the source and various unique identifiers for content checking.

**Parameters:**
N/A (Struct definition)

**Returns:**
N/A (Struct definition)

**Example:**
```rs
let entry = SeenEntry {
    source: "file://path/to/artifact".into(),
    representation: CompressionMode::Zlib,
    basis_hash: Some("abc123xyz".into()),
    content_hash: "def456uvw".into(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenSet](SeenSet.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
- [record](record.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
