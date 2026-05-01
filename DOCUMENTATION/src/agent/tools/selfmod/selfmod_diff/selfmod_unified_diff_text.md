## selfmod_unified_diff_text

**Syntax:**
```rs
fn selfmod_unified_diff_text(path: &str, old_content: &str, new_content: &str, ctx: usize) -> String
```

**Description:**
Generates a unified diff text representation of the changes between `old_content` and `new_content`. It handles the case where no changes occur by returning a specific status message.

**Parameters:**
- `path` — The file path to be displayed in the diff header.
- `old_content` — The original content of the file as a string slice.
- `new_content` — The proposed new content of the file as a string slice.
- `ctx` — The number of context lines to include around each change hunk.

**Returns:**
A formatted string containing the unified diff output, including headers and hunks (or a "no changes" message if the contents are identical).

**Example:**
```rs
let result = selfmod_unified_diff_text(
    "src/main.rs", 
    "fn main() {}\n", 
    "fn main() { println!(); }\n", 
    1
);
// Result: "--- src/main.rs\n+++ src/main.rs (proposed)\n@@ -1,1 +1,2 @@\n+ fn main() { println!(); }\n```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [selfmod_unified_diff_hunks](selfmod_unified_diff_hunks.md)
- [apply_unified_diff](apply_unified_diff.md)
- [Hunk](Hunk.md)
- [parse_hunk_header](parse_hunk_header.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
