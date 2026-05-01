## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON object defining the input schema for the `docs_list_ingested` tool, specifying an optional `scope` parameter. The returned structure describes the expected arguments as an object with string properties.

**Parameters:**
- `&self` — The instance of the tool calling this method (context provider).

**Returns:**
A `serde_json::Value` containing a JSON schema where:
- `type`: Set to `"object"`.
- `properties`: Contains a single key `scope`, defined as a string with a description indicating it accepts `'global'` (default), `'project'`, or `'any'` (both).

**Example:**
```rs
// Resulting JSON structure from schema():
{
  "type": "object",
  "properties": {
    "scope": {
      "type": "string",
      "description": "'global' (default), 'project', or 'any' (both)."
    }
  }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsListIngestedTool](DocsListIngestedTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
