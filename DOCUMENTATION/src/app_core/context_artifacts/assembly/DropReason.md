## DropReason

**Syntax:**
```rs
pub enum DropReason {
    Deduplicated,
    BudgetExceeded,
    LowerPriority,
    SupersededByDelta,
    ForcedRawMissing,
}
```

**Description:**
Defines the enumerated reasons why an artifact might be dropped or skipped during processing. This type indicates the specific constraint or condition that prevented inclusion.

**Parameters:**
N/A (This is a type definition.)

**Returns:**
N/A

**Example:**
```rs
let reason = DropReason::BudgetExceeded;
if reason == DropReason::LowerPriority {
    // Handle lower priority drop
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fmt](fmt.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
