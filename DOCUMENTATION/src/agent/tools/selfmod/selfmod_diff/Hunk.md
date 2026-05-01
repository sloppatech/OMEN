## Hunk

**Syntax:**
```rs
struct Hunk {
    old_start: usize, // 1-based line index
    lines: Vec<String>,
}
```

**Description:**
Represents a diff hunk containing the starting line number and all lines from that region of a file being compared. Used for tracking changes between source code versions during self-modification detection.

**Fields:**
- `old_start` — 1-based index indicating the first line of this hunk in the original file
- `lines` — vector containing all lines (including context) within this diff region

**Example:**
```rs
let hunk = Hunk {
    old_start: 42,
    lines: vec![
        "    // modified comment".to_string(),
        "fn new_function() {".to_string(),
    ],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selfmod_unified_diff_text](selfmod_unified_diff_text.md)
- [apply_unified_diff](apply_unified_diff.md)
- [parse_hunk_header](parse_hunk_header.md)
- [selfmod_unified_diff_hunks](selfmod_unified_diff_hunks.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
