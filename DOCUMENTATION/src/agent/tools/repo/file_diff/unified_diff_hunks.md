## unified_diff_hunks

**Syntax:**
```rs
fn unified_diff_hunks(old: &[&str], new: &[&str], ctx: usize) -> String
```

**Description:**
Computes a unified diff between two text sequences using an LCS-based algorithm and returns the result as a formatted string containing hunks. The function groups changes into chunks separated by `ctx` lines of context to improve readability.

**Parameters:**
- `old` — A slice of strings representing the original file content (one line per element).
- `new` — A slice of strings representing the modified file content.
- `ctx` — The number of context lines to include before and after each change block in a hunk.

**Returns:**
A string formatted according to the unified diff standard, containing headers (`@@ -start,count +start,count @@`) for each hunk followed by the line contents prefixed with space (unchanged), `-` (deleted), or `+` (added).

**Example:**
```rs
let old_lines = vec!["line 1", "line 2", "original"];
let new_lines = vec!["line 1", "line 2", "modified"];
let result = unified_diff_hunks(&old_lines, &new_lines, 0);
// Output: "@@ -3,1 +3,1 @@\n-original\n+modified\n"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Op](Op.md)
- [FileDiffTool](FileDiffTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
