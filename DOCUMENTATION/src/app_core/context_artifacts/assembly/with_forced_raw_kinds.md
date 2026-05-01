## with\_forced\_raw\_kinds

**Syntax:**
```rs
with_forced_raw_kinds(self, kinds: HashSet<ArtifactKind>) -> Self
```

**Description:**
Configures the assembly context to explicitly force specific raw kinds for artifact processing. This allows granular control over how different types of artifacts are interpreted during compilation or analysis.

**Parameters:**
- `kinds` — A set containing the desired `ArtifactKind` values that must be treated as raw within this context.

**Returns:**
A mutable reference to `self`, allowing for method chaining (fluent interface).

**Example:**
```rs
let assembly_context = AssemblyContext::with_forced_raw_kinds(
    HashSet::from([ArtifactKind::Header, ArtifactKind::Metadata])
);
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
