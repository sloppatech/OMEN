## hash_content

**Syntax:**
```rs
fn hash_content(content: &str) -> String
```

**Description:**
Calculates the SHA-256 cryptographic hash for the provided string content. The result is returned as a hexadecimal string representation.

**Parameters:**
- `content` — The input string slice whose hash needs to be calculated.

**Returns:**
A `String` containing the 64-character hexadecimal representation of the SHA-256 hash.

**Example:**
```rs
let data = "Hello World";
let hash_value = hash_content(data); // Example: 1e2c80b789c8a...
println!("{}", hash_value);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ArtifactKind](ArtifactKind.md)
- [fmt](fmt.md)
- [CompressionMode](CompressionMode.md)
- [fmt](fmt_2.md)
- [ArtifactPriority](ArtifactPriority.md)
- [ContextArtifact](ContextArtifact.md)
- [with_basis](with_basis.md)
<!-- OMEN:SEE_ALSO:END -->
