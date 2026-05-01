## fmt

**Syntax:**
```rs
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
```

**Description:**
Formats the enum instance (`&self`) into its corresponding string representation and writes it to the provided formatter.

**Parameters:**
- `f` — A mutable reference to the standard format buffer used for writing the output string.

**Returns:**
A `std::fmt::Result` indicating success or failure during the formatting process.

**Example:**
```rs
// Assuming 'my_context' is an instance of the enum type
let formatted_string = my_context.to_string(); // Uses the fmt method internally
println!("{}", formatted_string); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DropReason](DropReason.md)
- [DroppedArtifact](DroppedArtifact.md)
- [PromptAssemblyPlan](PromptAssemblyPlan.md)
- [total_tokens](total_tokens.md)
- [summary](summary.md)
- [ContextAssembler](ContextAssembler.md)
- [new](new.md)
- [with_dedup](with_dedup.md)
<!-- OMEN:SEE_ALSO:END -->
