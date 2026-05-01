## host_has_explicit_port

**Syntax:**
```rs
fn host_has_explicit_port(host: &str) -> bool
```

**Description:**
Determines whether a network address string explicitly contains a port number, validating both standard and bracketed IPv6 formats.

**Parameters:**
- `host` — The network host string to evaluate (e.g., "localhost" or "[::1]:8080").

**Returns:**
True if an explicit port is found and consists only of digits; otherwise false.

**Example:**
```rs
let has_port = host_has_explicit_port("192.168.1.1:5432"); // true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
