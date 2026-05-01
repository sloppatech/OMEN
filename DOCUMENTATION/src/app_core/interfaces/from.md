## from

**Syntax:**
```rs
fn from(err: anyhow::Error) -> Self
```

**Description:**
Creates a `DomainError` variant by converting the provided error into its string representation and wrapping it as a fatal failure.

**Parameters:**
- `err` — The underlying error instance to convert into a domain-specific fatal error.

**Returns:**
A `DomainError::Fatal` containing the stringified message of the input error.

**Example:**
```rs
let err = anyhow::anyhow!("Unexpected IO failure");
let domain_err: DomainError = err.into();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
