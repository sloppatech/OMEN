## ContextAssembler

**Syntax:**
```rs
ContextAssembler {
    token_budget: usize,
    dedup_enabled: bool,
    forced_raw_kinds: HashSet<ArtifactKind>
}
```

**Description:**
A configuration structure used to define the constraints and rules for assembling application context artifacts. It controls token usage, deduplication behavior, and artifact kind restrictions.

**Parameters:**
- `token_budget` — The maximum number of tokens allowed during the assembly process.
- `dedup_enabled` — Flag indicating whether duplicate artifact detection and removal should be performed.
- `forced_raw_kinds` — A set of specific artifact kinds that must be included, regardless of standard rules.

**Example:**
```rs
// Create an assembler context with a budget of 100 tokens, enabled deduplication,
// but forcing the inclusion of certain raw artifact kinds.
let assembler = ContextAssembler {
    token_budget: 100,
    dedup_enabled: true,
    forced_raw_kinds: HashSet::from([ArtifactKind::RawType]),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DropReason](DropReason.md)
- [fmt](fmt.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
