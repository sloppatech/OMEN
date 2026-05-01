## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object describing the required and optional parameters for the file search tool. The returned schema defines fields such as the regex pattern, search path, file glob filters, and result limiting options.

**Parameters:**
- `&self` — The receiver instance of the grep tool agent (no arguments passed to this method).

**Returns:**
A `serde_json::Value` containing a JSON object that specifies the schema structure, including property definitions for `pattern`, `path`, `glob`, `case_insensitive`, `context_lines`, and `max_results`, with `pattern` marked as required.

**Example:**
```rs
// Usage within a tool registration or validation routine
let json_schema = grep_tool.schema();
println!("{}", json_schema); 
/* Output: {"type":"object","properties":{...},"required":["pattern"]} */
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GrepFilesTool](GrepFilesTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
