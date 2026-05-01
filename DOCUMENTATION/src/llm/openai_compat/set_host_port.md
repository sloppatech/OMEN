## set_host_port

**Syntax:**
```rs
pub fn set_host_port(&self, host: String, port: u16)
```

**Description:**
Updates the configuration's connection parameters by setting the target host and port. This method acquires a lock on the internal configuration before modifying the values.

**Parameters:**
- `host` — The hostname or IP address of the LM Studio server as a String.
- `port` — The TCP port number (u16) for the connection.

**Example:**
```rs
// Update the connection target to localhost on default port 5000
lm_instance.set_host_port("localhost".to_string(), 5000);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
