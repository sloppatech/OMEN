## descriptions

**Syntax:**
```rs
pub fn descriptions(&self) -> String
```

**Description:**
Returns a formatted string containing the names and descriptions of all registered tools, each on a separate line prefixed with "-". This method is used to display available tool information in a human-readable format.

**Returns:**
A newline-separated string where each line follows the pattern "- {tool_name}: {tool_description}". Returns an empty string if no tools are registered.

**Example:**
```rs
// Assuming `catalog` contains two tools:
let output = catalog.descriptions();
println!("{}", output);

// Output:
// - add_numbers: Sums two integers
// - subtract_numbers: Subtracts second integer from first
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolCatalog](McpToolCatalog.md)
- [new](new.md)
- [set_tools](set_tools.md)
- [current_version](current_version.md)
- [snapshot](snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
