## total_tokens

**Syntax:**
```rs
total_tokens(): usize
```

**Description:**
Calculates the estimated total number of tokens contained within all included artifacts.

**Parameters:**
- None

**Returns:**
The sum of the token estimates for every artifact in the `included` list, represented as a `usize`.

**Example:**
```rs
let count = context_artifacts.total_tokens();
// count is the total estimated size of all assembled content in tokens.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DropReason](DropReason.md)
- [fmt](fmt.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
