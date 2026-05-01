## apply_unified_diff

**Syntax:**
```rs
fn apply_unified_diff(path: &str, old_content: &str, unified_diff: &str) -> Result<String>
```

**Description:**  
Applies a unified diff to a file's original content, returning the modified text or an error if invalid. Handles context matching, deletions, and additions while preserving line endings.

**Parameters:**
- `path` — File path for error messages (e.g., "src/file.rs")
- `old_content` — Original file content before applying changes
- `unified_diff` — Unified diff string to apply (with @@ headers)

**Returns:**  
Modified content as a String, or an error if the diff is invalid/mismatched.

**Example:**
```rs
let old = "line1\nline2\nline3";
let diff = "@@ -1,3 +1,4 @@\n line1\n+new_line\n line2\n line3";
apply_unified_diff("test.rs", old, &diff)?; // Returns: "line1\nnew_line\nline2\nline3"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Hunk](Hunk.md)
- [parse_hunk_header](parse_hunk_header.md)
- [selfmod_unified_diff_text](selfmod_unified_diff_text.md)
- [selfmod_unified_diff_hunks](selfmod_unified_diff_hunks.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
