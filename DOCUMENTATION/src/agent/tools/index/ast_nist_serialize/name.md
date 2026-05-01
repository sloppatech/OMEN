## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the canonical identifier string used to reference this specific tool within the agent system.

**Returns:**
A static string slice containing the literal "ast_nist_serialize".

**Example:**
```rs
let tool_name = my_tool.name();
assert_eq!(tool_name, "ast_nist_serialize");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNistSerializeTool](AstNistSerializeTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
