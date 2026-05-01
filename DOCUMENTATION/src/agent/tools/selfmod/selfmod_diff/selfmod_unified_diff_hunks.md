## selfmod_unified_diff_hunks

**Syntax:**
```rs
fn selfmod_unified_diff_hunks(old: &[&str], new: &[&str], ctx: usize) -> String
```

**Description:**
Computes a unified diff between two sequences of strings (`old` and `new`) using the longest common subsequence algorithm. The function generates standard diff hunks with context lines controlled by the `ctx` parameter, returning the result as a formatted string suitable for patch files.

**Parameters:**
- `old` — A slice of string slices representing the original content to compare.
- `new` — A slice of string slices representing the new content to compare.
- `ctx` — The number of context lines (unmodified lines) to include at the start and end of each diff hunk.

**Returns:**
A formatted string containing one or more unified diff hunks, where modified sections are marked with `-` for deletions and `+` for additions, separated by standard headers (`@@`).

**Example:**
```rs
let old_lines = ["line 1", "line 2", "line 3"];
let new_lines = ["line 1", "modified line", "line 3"];
let diff = selfmod_unified_diff_hunks(&old_lines, &new_lines, 1);
// Output:
// @@ -1,3 +1,3 @@
//  line 1
// -line 2
// +modified line
//  line 3
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Op](Op.md)
- [selfmod_unified_diff_text](selfmod_unified_diff_text.md)
- [apply_unified_diff](apply_unified_diff.md)
- [Hunk](Hunk.md)
- [parse_hunk_header](parse_hunk_header.md)
<!-- OMEN:SEE_ALSO:END -->
