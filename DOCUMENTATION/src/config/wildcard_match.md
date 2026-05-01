## wildcard_match

**Syntax:**
```rs
fn wildcard_match(pattern: &str, value: &str) -> bool
```

**Description:**
Determines whether a string matches a pattern containing `*` wildcards. The function returns `false` if the pattern lacks wildcards, otherwise it verifies that all literal segments appear in the value in the specified order.

**Parameters:**
- `pattern` — The pattern string to match against, which may contain `*` as a wildcard.
- `value` — The input string to test for a match.

**Returns:**
`true` if the value satisfies the wildcard matching rules; `false` otherwise.

**Example:**
```rs
let is_match = wildcard_match("src/*.rs", "src/main.rs");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [VerifierEndpoint](VerifierEndpoint.md)
- [EpistemicPolicyConfig](EpistemicPolicyConfig.md)
<!-- OMEN:SEE_ALSO:END -->
