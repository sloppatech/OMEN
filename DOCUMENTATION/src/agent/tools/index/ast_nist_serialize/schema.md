## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object describing the parameters for serializing an AST in NIST format. This schema is maintained to ensure drop-in compatibility with `ast_nit_serialize`.

**Parameters:**
None (instance method).

**Example:**
```rs
let tool = AstNistSerializer::new();
let json_schema: serde_json::Value = tool.schema();
// Returns a JSON object defining "path", "include_unnamed", etc.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNistSerializeTool](AstNistSerializeTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
