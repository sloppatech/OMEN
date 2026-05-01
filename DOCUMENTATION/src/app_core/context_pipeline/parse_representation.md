## parse_representation

**Syntax:**
```rs
fn parse_representation(rep: &str) -> &'static str;
```

**Description:**
Normalizes a representation identifier string by trimming whitespace and converting it to lowercase. It returns the canonical form for recognized identifiers ("ast_nit", "hybrid") or defaults to "code" for unrecognized values.

**Parameters:**
- `rep` — The input string representing the data format type.

**Returns:**
A static string slice indicating the parsed representation: `"ast_nit"`, `"hybrid"`, or `"code"`.

**Example:**
```rs
// Input variations all resolve to their canonical form
let result1 = parse_representation("  HYBRID  "); // Returns "hybrid"
let result2 = parse_representation("AST_NIT");    // Returns "ast_nit"
let result3 = parse_representation("invalid");    // Returns "code"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
