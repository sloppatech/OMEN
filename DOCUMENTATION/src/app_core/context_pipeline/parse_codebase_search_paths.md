## parse_codebase_search_paths

**Syntax:**
```rs
fn parse_codebase_search_paths(output: &str) -> Vec<String>
```

**Description:**
Parses a formatted string output to extract unique file paths that contain code spans (ranges). It filters lines based on the presence of start and end line numbers separated by a hyphen.

**Parameters:**
- `output` — A string slice containing the raw output where each line follows a format like `src/lib.rs:10-30: ...`.

**Returns:**
A vector of unique file paths (as strings) that were identified as having valid code spans, sorted alphabetically.

**Example:**
```rs
let input = "src/main.rs:5-20: error\nsrc/util.rs: no span here\nsrc/lib.rs:10-30: warning";
let paths = parse_codebase_search_paths(input);
// Result: ["src/lib.rs", "src/main.rs"] (in sorted order)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
