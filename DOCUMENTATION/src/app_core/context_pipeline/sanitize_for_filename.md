## sanitize_for_filename

**Syntax:**
```rs
fn sanitize_for_filename(input: &str) -> String
```

**Description:**
Returns a new string where all characters not allowed in filenames (alphanumerics, hyphens, and underscores) are replaced with an underscore. This ensures the input is safe for use as a filesystem filename.

**Parameters:**
- `input` — The source string to be sanitized.

**Returns:**
A sanitized `String` containing only safe characters.

**Example:**
```rs
// Input: "my-file (1).txt"
// Output: "my-file__1_txt"
let safe_name = sanitize_for_filename("my-file (1).txt");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
<!-- OMEN:SEE_ALSO:END -->
