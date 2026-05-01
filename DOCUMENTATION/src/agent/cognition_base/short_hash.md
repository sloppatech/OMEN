## short_hash

**Syntax:**
```rs
fn short_hash(s: &str) -> String
```

**Description:**
Computes the SHA-256 hash of a given string and returns the first 12 characters of the resulting hexadecimal digest. This function provides a compact, unique identifier for input strings.

**Parameters:**
- `s` — The input string to be hashed.

**Returns:**
A `String` containing exactly 12 lowercase hexadecimal characters representing the truncated hash.

**Example:**
```rs
let id = short_hash("example_data");
// Returns a 12-character hex string, e.g., "a3f5b9c1d4e6"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [summarize_adrs](summarize_adrs.md)
- [tool_signatures](tool_signatures.md)
<!-- OMEN:SEE_ALSO:END -->
