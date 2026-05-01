## assemble

**Syntax:**
```rs
fn assemble(
    &self,
    candidates: Vec<ContextArtifact>,
    seen: &mut SeenSet,
) -> PromptAssemblyPlan
```

**Description:**
Assembles a final plan of artifacts from a list of candidates by applying strict filtering rules based on priority, required compression modes, budget constraints, and deduplication logic.

**Parameters:**
- `candidates` — A mutable vector of all potential context artifacts to be evaluated for inclusion in the prompt assembly plan.
- `seen` — A mutable set tracker used internally to detect and handle duplicate artifacts during the assembly process.

**Returns:**
A `PromptAssemblyPlan` containing the final list of included artifacts, along with records of any dropped artifacts (and their reasons) and token usage totals per artifact kind.

**Example:**
```rs
let candidates = vec![/* ... */];
let mut seen_set = SeenSet::default();
let plan = self.assemble(candidates, &mut seen_set);
// 'plan' now holds the optimized set of artifacts for the prompt.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DropReason](DropReason.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [fmt](fmt.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
