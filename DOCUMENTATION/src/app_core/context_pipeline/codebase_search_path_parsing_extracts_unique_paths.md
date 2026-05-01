## codebase_search_path_parsing_extracts_unique_paths

**Syntax:**
```rs
fn codebase_search_path_parsing_extracts_unique_paths()
```

**Description:**
This test function verifies that `parse_codebase_search_paths` correctly extracts unique file paths from a formatted string containing code chunks and ignores non-matching lines. It asserts that the resulting vector contains only "src/a.rs" and "src/b.rs", removing duplicates.

**Parameters:**
None (Unit Test)

**Returns:**
N/A (Test function)

**Example:**
```rs
// Minimal usage example of the parsed output behavior
let input = r#"
## Code chunks
src/a.rs:10-20: foo
src/b.rs:1-2: bar
src/a.rs:30-40: baz
not a match
"#;

let paths = parse_codebase_search_paths(input);
// Result: ["src/a.rs", "src/b.rs"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
<!-- OMEN:SEE_ALSO:END -->
