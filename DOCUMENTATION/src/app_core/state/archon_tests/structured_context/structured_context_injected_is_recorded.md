## structured_context_injected_is_recorded

**Syntax:**
```rs
fn structured_context_injected_is_recorded()
```

**Description:**
Verifies that a `StructuredContextInjected` system event correctly populates the `ArchonState` and is retrievable via `last_structured_context`. The test confirms all context fields (hash, file count, representation, supplement blocks) are preserved after state application.

**Parameters:**
None

**Returns:**
None
