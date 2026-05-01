## records_file_activity_deduped

**Syntax:**
```rs
fn records_file_activity_deduped()
```

**Description:**
Test function that verifies file activity tracking correctly deduplicates repeated read and modification events within a session.

**Parameters:**
None

**Returns:**
N/A (test function)

**Example:**
```rs
// minimal usage example
let mut s = make_session();
s.record_file_read("src/a.rs");
assert_eq!(s.files_read_since_compaction, vec!["src/a.rs"]);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session](make_session.md)
- [strip_context_boundary_removes_block](strip_context_boundary_removes_block.md)
- [keep_recent_cut_index_prefers_user_boundary](keep_recent_cut_index_prefers_user_boundary.md)
<!-- OMEN:SEE_ALSO:END -->
