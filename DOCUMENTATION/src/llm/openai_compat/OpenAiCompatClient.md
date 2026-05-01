## OpenAiCompatClient

**Syntax:**
```rs
pub struct OpenAiCompatClient {
    config: parking_lot::Mutex<LlmConfig>,
    client: reqwest::Client,
    gate: Arc<Semaphore>,
}
```

**Description:**
LM Studio client for communicating with local LLM servers. Provides thread-safe access to configuration and HTTP requests with rate limiting through semaphore gating.

**Parameters:**
- `config` — Thread-safe configuration storage wrapped in Mutex for concurrent access
- `client` — reqwest HTTP client instance for API communication
- `gate` — Arc-wrapped semaphore controlling request concurrency/flow control

**Returns:**
N/A (struct definition only)

**Example:**
```rs
// Create a new LM Studio client with configuration and rate limiting
let client = OpenAiCompatClient::new(config, max_concurrent);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
