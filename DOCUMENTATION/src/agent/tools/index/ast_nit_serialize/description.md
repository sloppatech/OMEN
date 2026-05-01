## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns a descriptive string explaining that the tool serializes Rust source files into a compact, deterministic AST representation (AST(NIT)-inspired). This format is optimized for LLM context to reduce token pressure while preserving essential lexical details like identifiers and literals.

**Parameters:**
None

**Example:**
```rs
let tool = MyTool::new();
println!("{}", tool.description());
// Output: "Serialize a Rust source file into a compact, deterministic AST string..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitSerializeTool](AstNitSerializeTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_line_range](extract_line_range.md)
<!-- OMEN:SEE_ALSO:END -->
