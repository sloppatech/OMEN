## McpTransport

**Syntax:**
```rs
pub enum MccpTransport {
    #[default]
    Stdio,
    Sse,
}
```

**Description:**  
Defines communication transport types for MCP (Multi-Channel Protocol) operations. `Stdio` handles standard I/O streams while `Sse` uses Server-Sent Events.

**Example:**
```rs
// Use default transport (Stdio)
let transport = McpTransport::default(); 

// Explicitly use SSE transport
let sse_transport = McpTransport::Sse;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
- [default](default_8.md)
<!-- OMEN:SEE_ALSO:END -->
