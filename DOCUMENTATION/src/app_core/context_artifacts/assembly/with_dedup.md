## with_dedup

**Syntax:**
```rs
with_dedup(self, dedup_enabled: bool) -> Self
```

**Description:**
Sets the deduplication status for the context artifact builder. This is commonly used in a fluent interface pattern.

**Parameters:**
- `dedup_enabled` — A boolean value indicating whether deduplication should be active.

**Returns:**
A modified instance of the context artifact builder (`Self`), allowing method chaining.

**Example:**
```rs
let builder = ContextArtifact::new();
let optimized_builder = builder.with_dedup(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DropReason](DropReason.md)
- [fmt](fmt.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
