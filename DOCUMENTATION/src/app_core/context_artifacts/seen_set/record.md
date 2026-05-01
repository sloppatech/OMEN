## record

**Syntax:**
```rs
record(&mut self, source: &str, representation: &CompressionMode, basis_hash: Option<String>, content_hash: &str)
```

**Description:**
Records a new observed context entry into the internal set, automatically trimming older entries if the capacity limit is reached.

**Parameters:**
- `source` — The source identifier of the context artifact.
- `representation` — The compression mode used for this representation.
- `basis_hash` — An optional hash identifying the basis material used (can be `None`).
- `content_hash` — The content hash representing the observed data.

**Example:**
```rs
// Assuming 'seen' is an instance of the struct containing record()
let source = "file:///path/to/data";
let mode = CompressionMode::LZ4;
seen.record(source, &mode, None, "abcdef123");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenEntry](SeenEntry.md)
- [len](len.md)
- [SeenSet](SeenSet.md)
- [new](new.md)
- [is_duplicate](is_duplicate.md)
- [has_seen_source](has_seen_source.md)
- [last_basis_for](last_basis_for.md)
- [last_content_hash_for](last_content_hash_for.md)
<!-- OMEN:SEE_ALSO:END -->
