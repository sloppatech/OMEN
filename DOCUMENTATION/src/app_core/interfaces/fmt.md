## fmt

**Syntax:**
```rs
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
```

**Description:**
Formats the `DomainError` enum variant into a human-readable string for display. It prefixes each error type with its specific label (e.g., "Retryable", "Fatal") followed by the contained message.

**Parameters:**
- `f` — A mutable reference to the output formatter buffer where the formatted string is written.

**Returns:**
A `Result` indicating success or failure of the formatting operation.

**Example:**
```rs
let err = DomainError::InvalidInput("missing field".to_string());
println!("{}", err); // Output: Invalid input: missing field
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
