## PromptAssemblyPlan

**Syntax:**
```rs
struct PromptAssemblyPlan {
    included: Vec<ContextArtifact>,
    dropped: Vec<DroppedArtifact>,
    token_totals: HashMap<ArtifactKind, usize>
}
```

**Description:**
A container structure that holds the plan for assembling a prompt by tracking which context artifacts are included and which have been dropped. It also maintains token usage statistics across artifact types.

**Parameters:**
- `included` — A list of all `ContextArtifact` objects selected to be used in the final prompt assembly.
- `dropped` — A list of `DroppedArtifact` records detailing artifacts that were intentionally excluded from the assembly plan.
- `token_totals` — A map summarizing the total token count consumed by each type of artifact included in the plan.

**Returns:**
N/A (Structure)

**Example:**
```rs
use std::collections::HashMap;
// Assume ContextArtifact, DroppedArtifact, and ArtifactKind are defined elsewhere.

let mut totals = HashMap::new();
totals.insert(ArtifactKind::Code, 150);

let plan = PromptAssemblyPlan {
    included: vec![/* ... artifacts ... */],
    dropped: vec![/* ... dropped items ... */],
    token_totals: totals,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DroppedArtifact](DroppedArtifact.md)
- [DropReason](DropReason.md)
- [fmt](fmt.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
