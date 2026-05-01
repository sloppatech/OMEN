## compute_hash

**Syntax:**
```rs
fn compute_hash(content: &str) -> String
```

**Description:**
Calculates the SHA-256 cryptographic hash of the provided string content and returns it as a hexadecimal formatted `String`.

**Parameters:**
- `content` — The input string slice to be hashed.

**Returns:**
A lowercase hexadecimal string representation of the 256-bit hash digest.

**Example:**
```rs
let result = compute_hash("Hello, World!");
// Result: "a591a6d40bf420404a011733cfb7b190d62c65bf0bcda32b57b277d9ad9f146e" (example)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
<!-- OMEN:SEE_ALSO:END -->
