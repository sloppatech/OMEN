## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Performs impact analysis on specified files and symbols by expanding a dependency graph within configured limits. It generates a textual report detailing affected nodes, traversal paths, and suggests relevant test cases for validation.

**Parameters:**
- `args` — A JSON object containing:
  - `files`: An array of file path strings to include as seeds.
  - `symbols`: An array of objects with fields `file`, `name`, `line`, and `kind`.
  - `max_depth`: Maximum traversal depth (clamped to 0–6, default 2).
  - `max_nodes`: Maximum nodes to return (clamped to 1–2000, default 200).
- `_security` — Security configuration reference (unused in logic).
- `config` — System configuration containing storage backend settings and paths.

**Returns:**
A formatted string report containing the analysis results, node details with reason chains, and suggested validation commands (e.g., `cargo test`).

**Example:**
```rs
// Usage example:
let args = serde_json::json!({
    "files": ["src/main.rs"],
    "symbols": [
        { "file": "src/lib.rs", "name": "process_data", "line": 42, "kind": "function" }
    ],
    "max_depth": 3,
    "max_nodes": 500
});

let result = tool.execute(args, &security_config, &system_config).await?;
println!("{}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [schema](schema.md)
- [ImpactAnalyzeTool](ImpactAnalyzeTool.md)
- [description](description.md)
- [impact_analyze_suggests_targeted_tests_when_present](impact_analyze_suggests_targeted_tests_when_present.md)
<!-- OMEN:SEE_ALSO:END -->
