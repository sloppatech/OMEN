## Op

**Syntax:**
```rs
enum Op {
        Same(usize, usize),
        Del(usize),
        Add(usize),
    }
```

**Description:**
Represents an operation type within a self-modifying code diff calculation. Each variant indicates whether indices match or represent deletions and additions.

**Parameters:**
- `Same` — Takes two `usize` values representing matching index ranges in the compared sequences.
- `Del` — Takes one `usize` value representing the size of a deleted segment.
- `Add` — Takes one `usize` value representing the size of an added segment.

**Example:**
```rs
// Creating a diff operation instance
let op = Op::Same(0, 10);
// or using pattern matching to handle operations
match op {
    Op::Del(len) => println!("Deleted {} bytes", len),
    _ => println!("Matched"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selfmod_unified_diff_text](selfmod_unified_diff_text.md)
- [apply_unified_diff](apply_unified_diff.md)
- [Hunk](Hunk.md)
- [parse_hunk_header](parse_hunk_header.md)
- [selfmod_unified_diff_hunks](selfmod_unified_diff_hunks.md)
<!-- OMEN:SEE_ALSO:END -->
