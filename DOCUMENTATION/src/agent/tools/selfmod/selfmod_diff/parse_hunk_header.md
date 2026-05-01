## parse_hunk_header

**Syntax:**
```rs
fn parse_hunk_header(s: &str) -> Result<(usize, usize, usize, usize)>
```

**Description:**
Parses a unified diff hunk header string to extract the line ranges for the old and new versions of the file. It handles standard formats like `@@ -3,2 +3,3 @@` and defaults counts to 1 if omitted.

**Parameters:**
- `s` — The hunk header string to parse (e.g., `"@@ -3,2 +3,3 @@ optional"`).

**Returns:**
A tuple containing four values: `(old_start, old_count, new_start, new_count)`. These represent the starting line number and number of lines for the old file and the new file respectively.

**Example:**
```rs
// Input: "@@ -10,5 +12,4 @@"
let result = parse_hunk_header("@@ -10,5 +12,4 @@")?;
// Returns: Ok((10, 5, 12, 4))

// Input: "@@ -1 +1 @@" (counts omitted)
let result = parse_hunk_header("@@ -1 +1 @@")?;
// Returns: Ok((1, 1, 1, 1))
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selfmod_unified_diff_text](selfmod_unified_diff_text.md)
- [apply_unified_diff](apply_unified_diff.md)
- [Hunk](Hunk.md)
- [selfmod_unified_diff_hunks](selfmod_unified_diff_hunks.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
