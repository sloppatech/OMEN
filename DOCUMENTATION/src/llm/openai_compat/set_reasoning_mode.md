## set_reasoning_mode

**Syntax:**
```rs
pub fn set_reasoning_mode(&self, enabled: bool)
```

**Description:**  
Sets whether reasoning mode is active in the configuration by updating the locked state safely.

**Parameters:**
- `enabled` — true to enable reasoning mode, false to disable it

**Example:**
```rs
// Enable reasoning mode
lm_instance.set_reasoning_mode(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
