## normalize_sig

**Syntax:**
```rs
fn normalize_sig(s: &str) -> String
```

**Description:**
Deterministically collapses consecutive whitespace characters in the input string into single spaces and trims leading/trailing whitespace. This ensures a consistent format for signatures regardless of their original spacing.

**Parameters:**
- `s` — The input string slice containing the signature to be normalized.

**Returns:**
A new `String` with all internal whitespace sequences reduced to single spaces and surrounding whitespace removed.

**Example:**
```rs
// Input: "  int   main( )  "
// Output: "int main( )"
let result = normalize_sig("  int   main( )  ");
assert_eq!(result, "int main( )");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [extract_tags](extract_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [extract_rust_tags](extract_rust_tags.md)
- [rust_item_signature](rust_item_signature.md)
- [extract_go_tags](extract_go_tags.md)
- [extract_c_tags](extract_c_tags.md)
<!-- OMEN:SEE_ALSO:END -->
