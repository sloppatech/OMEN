## StreamEvent

**Syntax:**
```rs
pub enum StreamEvent {
    Chunk(String),
    Done(Option<String>),
    Stop(Option<String>, String),
    Error(String),
}
```

**Description:**
Represents the discrete events emitted during a streaming process, distinguishing between data chunks, completion signals, explicit stop conditions, and errors.

**Parameters:**
- `Chunk` — Variant carrying an accumulated string of data content.
- `Done` — Variant containing an optional message indicating normal stream termination.
- `Stop` — Variant containing the final content (optional) and a specific finish reason string.
- `Error` — Variant carrying the error message string describing the failure.

**Example:**
```rs
match event {
    StreamEvent::Chunk(data) => println!("Received: {}", data),
    StreamEvent::Stop(content, reason) => println!("Stopped: {} ({})", content.unwrap_or_default(), reason),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
