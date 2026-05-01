## new

**Syntax:**
```rs
pub fn new(config: LlmConfig) -> Self
```

**Description:**
Creates a new instance of the `LmStudio` client with an initialized configuration, HTTP client, and concurrency semaphore.

**Parameters:**
- `config` — The `LlmConfig` struct containing the settings for the LM Studio connection.

**Returns:**
A new `Self` (instance of the client) ready for use.

**Example:**
```rs
let config = LlmConfig { /* ... */ };
let client = LmStudio::new(config);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
