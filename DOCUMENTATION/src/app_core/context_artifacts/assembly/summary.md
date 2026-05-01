## summary

**Syntax:**
```rs
fn summary(&self) -> String
```

**Description:**
Generates a concise, human-readable string summarizing the token analysis results, detailing counts for included tokens, dropped tokens, total tokens, and all detected token kinds.

**Parameters:**
- `&self` — Reference to the instance containing token totals and status flags.

**Returns:**
A formatted string that summarizes the overall scope of the analyzed code structure.

**Example:**
```rs
let context = // ... initialize context object
let summary_report = context.summary(); 
// Example output: "included=5 dropped=1 total_tokens=6 [identifier, keyword]"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [total_tokens](total_tokens.md)
- [DropReason](DropReason.md)
- [fmt](fmt.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
