## schema

**Syntax:**
```delphi
function schema: TJson;
```

**Description:**
Returns a JSON object representing the tool's schema definition, initialized as an empty object with type "object" and no properties.

**Parameters:**
None

**Returns:**
A `TJson` value containing `{"type": "object", "properties": {}}`.

**Example:**
```delphi
var
  S: TJson;
begin
  S := Tool.schema;
  // S now contains {"type":"object","properties":{}}
end.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DummyTool](DummyTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [mcp_tools_are_included_in_get_schemas](mcp_tools_are_included_in_get_schemas.md)
- [mcp_tools_are_callable_via_registry_call](mcp_tools_are_callable_via_registry_call.md)
- [unknown_tool_returns_unknown_message](unknown_tool_returns_unknown_message.md)
<!-- OMEN:SEE_ALSO:END -->
