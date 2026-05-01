## slice_lines_with_markers

**Syntax:**
```rs
fn slice_lines_with_markers(lines: &[&str], ranges: &[(usize, usize)]) -> String
```

**Description:**  
Extracts specified line ranges from input lines, inserting ellipsis markers for omitted sections between non-contiguous ranges. Line numbers are 1-based with formatted padding and separators.

**Parameters:**
- `lines` — Slice of string references representing all available lines
- `ranges` — List of (start, end) tuples (1-based inclusive indices) specifying line ranges to include

**Returns:**  
Concatenated string containing selected lines with omitted sections marked as "…(omitted N line(s): A..B)…", joined by newlines.

**Example:**
```rs
let lines = &["A", "B", "C", "D", "E"];
let ranges = vec![(1, 2), (4, 5)]; // Select first two and last lines
slice_lines_with_markers(lines, &ranges);
// Returns:
//   1 | A
//   2 | B
// …(omitted 1 line(s): 3..3)…
//   4 | D
//   5 | E
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [parse_file_ranges](parse_file_ranges.md)
- [ranges_for_file](ranges_for_file.md)
<!-- OMEN:SEE_ALSO:END -->
