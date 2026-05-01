## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object that defines the required input parameters for the memory deletion tool. It specifies the structure of the `ids` array and the optional `scope` string.

**Parameters:**
- None (instance method).

**Returns:**
A `serde_json::Value` containing an object with `type`, `properties`, and `required` fields defining the schema constraints.

**Example:**
```rs
let tool = MemoryDelete;
let json_schema = tool.schema();
// Result: {"type":"object","properties":{"ids":{...},"scope":{...}},"required":["ids"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryDeleteTool](MemoryDeleteTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
