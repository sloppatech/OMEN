## parse_scp_hash

**Syntax:**
```rs
fn parse_scp_hash(tool_output: &str) -> Option<String>
```

**Description:**
Extracts the build hash from tool output lines prefixed with "SCP built:". Returns None if no valid line is found.

**Parameters:**
- `tool_output` — The raw string containing command-line tool output to parse.

**Returns:**
Some(String) containing the extracted hash, or None if not found.

**Example:**
```rs
let output = "SCP built: 9f8e7d6c\nCompiling...";
if let Some(hash) = parse_scp_hash(output) {
    println!("Hash: {}", hash);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
