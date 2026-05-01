## base_url

**Syntax:**
```rs
pub fn base_url(&self) -> String
```

**Description:**
Constructs a valid base URL by normalizing the configured host and port, automatically adding the HTTP scheme where required or preserving it if already present.

**Returns:**
A fully qualified string representing the server address (e.g., "http://localhost:1234").

**Example:**
```rs
let client = LmStudio::new(config);
let url = client.base_url();
// Returns a complete URL suitable for API requests
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [host_has_explicit_port](host_has_explicit_port.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
