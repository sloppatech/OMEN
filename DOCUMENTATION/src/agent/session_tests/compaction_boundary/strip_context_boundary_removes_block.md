## strip_context_boundary_removes_block

**Syntax:**
```rs
fn strip_context_boundary_removes_block()
```

**Description:**
Verifies that the `strip_context_boundary` function correctly removes the "Context boundary" section from a session summary, leaving only the Goal and Progress sections.

**Example:**
```rs
// minimal usage example
let summary = "## Goal\nx\n\n## Progress\ny\n\n## Context boundary (files active before summary)\nRead: a\nModified: b\n";
assert_eq!(Session::strip_context_boundary(summary), "## Goal\nx\n\n## Progress\ny");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session](make_session.md)
- [records_file_activity_deduped](records_file_activity_deduped.md)
- [keep_recent_cut_index_prefers_user_boundary](keep_recent_cut_index_prefers_user_boundary.md)
<!-- OMEN:SEE_ALSO:END -->
