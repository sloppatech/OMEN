## WebSearchState

**Syntax:**
```rs
struct WebSearchState {
    last_request: Option<Instant>,
    cooldown_until: Option<Instant>,
    backoff_ms: u64,
    cache: HashMap<String, (Instant, String)>,
}
```

**Description:**
Represents the internal state for a web search agent, managing request timing, rate limiting cooldowns, and result caching. It ensures that requests adhere to configured backoff policies while storing recent results with timestamps.

**Parameters:**
- `last_request` — The timestamp of the most recent search request; `None` if no requests have been made yet.
- `cooldown_until` — The specific time at which the agent is allowed to make its next request after a rate limit or backoff trigger.
- `backoff_ms` — The base duration in milliseconds to wait before retrying a failed or throttled search.
- `cache` — A map of search queries to tuples containing the result timestamp and the cached response string, used to avoid redundant network calls.

**Returns:**
N/A (Struct definition).

**Example:**
```rs
// Initialization with default values in Rust
let state = WebSearchState {
    last_request: None,
    cooldown_until: None,
    backoff_ms: 1000,
    cache: HashMap::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
- [ReadTracker](ReadTracker.md)
<!-- OMEN:SEE_ALSO:END -->
