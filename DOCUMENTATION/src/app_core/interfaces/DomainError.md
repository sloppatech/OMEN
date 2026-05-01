## DomainError

**Syntax:**
```rs
pub enum DomainError {
    Retryable(String),
    Fatal(String),
    InvalidInput(String),
    NotFound(String),
    ConnectionFailed(String),
    SerializationError(String),
}
```

**Description:**
Represents a comprehensive set of domain-specific error conditions within the application core, categorized by their severity and origin. Each variant wraps a descriptive `String` to provide context for handling or logging the failure.

**Parameters:**
- `variant_name(String)` — A human-readable message describing the specific cause of this particular error instance (e.g., "Connection timed out" for `ConnectionFailed`).

**Example:**
```rs
// Handling a generic domain error in Rust
match handle_request() {
    Err(DomainError::Retryable(msg)) => {
        println!("Retrying: {}", msg);
    }
    Err(DomainError::NotFound(msg)) => {
        show_404_page(&msg);
    }
    _ => log_error("Unhandled domain error"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
