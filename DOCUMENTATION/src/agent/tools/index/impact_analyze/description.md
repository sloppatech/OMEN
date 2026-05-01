## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns a textual representation of the tool's purpose, defining it as a graph-based impact analysis over GraphStore. The analysis expands from seed files or symbols using bounded BFS and explains the inclusion rationale for each node.

**Parameters:**
None (instance method).

**Example:**
```rs
let tool = ImpactAnalyzer::new(graph_store);
println!("{}", tool.description());
// Output: "Graph-based impact analysis over GraphStore. Expands from seed files/symbols using bounded BFS and explains why each node was included."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ImpactAnalyzeTool](ImpactAnalyzeTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [impact_analyze_suggests_targeted_tests_when_present](impact_analyze_suggests_targeted_tests_when_present.md)
<!-- OMEN:SEE_ALSO:END -->
