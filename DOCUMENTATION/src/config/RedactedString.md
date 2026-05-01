## RedactedString

**Syntax:**
```rs
pub struct RedactedString(pub String);
```

**Description:**
A wrapper struct used to hold a string value that should be treated as sensitive or redacted data. It encapsulates a `String` while allowing for custom display logic to prevent accidental exposure of the underlying content.

**Parameters:**
- None (Constructor takes one implicit argument)

**Example:**
```rs
let secret = RedactedString(String::from("super-secret-password"));
// Displaying 'secret' would typically show a placeholder rather than "super-secret-password"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
