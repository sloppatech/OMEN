## DroppedArtifact

**Syntax:**
```rs
pub struct DroppedArtifact {
    pub artifact: ContextArtifact,
    pub reason: DropReason,
}
```

**Description:**
Represents an artifact that was dropped or discarded during the application's execution lifecycle. It packages both the item and the reason for its disposal.

**Example:**
```rs
let dropped = DroppedArtifact { 
    artifact: ContextArtifact::BuildOutput("file.bin".to_string()), 
    reason: DropReason::UserCancellation 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DropReason](DropReason.md)
- [fmt](fmt.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
