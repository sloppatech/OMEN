## tool_signatures

**Syntax:**
```rs
fn tool_signatures(tools: &ToolRegistry) -> Vec<String>
```

**Description:**
Generates a sorted, human-readable list of available tool signatures from the registry. It formats each tool with its name, required parameters, and property list, truncating the output to 40 entries for brevity.

**Parameters:**
- `tools` — A reference to the `ToolRegistry` containing the tools whose schemas are to be processed.

**Returns:**
A vector of formatted strings representing each tool's signature (e.g., `"tool_name (required: arg1, arg2; props: x, y)"`).

**Example:**
```rs
let registry = ToolRegistry::new();
// ... register tools ...
let signatures = tool_signatures(&registry);
println!("Available tools:\n{}", signatures.join("\n"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [short_hash](short_hash.md)
- [summarize_adrs](summarize_adrs.md)
<!-- OMEN:SEE_ALSO:END -->
