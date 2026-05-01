## new

**Syntax:**
```rs
fn new(token_budget: usize) -> Self
```

**Description:**
Creates a new instance of the context artifact with a specified token budget and default settings.

**Parameters:**
- `token_budget` — The maximum number of tokens allowed for this context artifact.

**Example:**
```rs
// Initialize the context artifact with 1024 tokens
var myContext: ContextArtifact := new(1024);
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
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
