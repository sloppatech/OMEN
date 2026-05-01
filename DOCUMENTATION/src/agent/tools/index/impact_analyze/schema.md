## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the input parameters for the impact analysis tool. The schema specifies requirements for file paths, symbol definitions, and traversal constraints.

**Parameters:**
- *None* (Instance method returning configuration metadata).

**Returns:**
A `serde_json::Value` containing a structured schema with properties for:
- **files**: An array of seed file path strings relative to the graph root.
- **symbols**: An array of symbol objects, where each object requires `file`, `name`, and `line` (integer), with an optional `kind`.
- **max_depth**: An integer defining the maximum Breadth-First Search (BFS) traversal depth (default 2).
- **max_nodes**: An integer limiting the total number of nodes returned in the analysis result (default 200).

**Example:**
```rs
// Usage within an agent to validate input arguments
let json_input: serde_json::Value = tool.schema();
println!("Impact Analysis requires: {}", json_input);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ImpactAnalyzeTool](ImpactAnalyzeTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [impact_analyze_suggests_targeted_tests_when_present](impact_analyze_suggests_targeted_tests_when_present.md)
<!-- OMEN:SEE_ALSO:END -->
