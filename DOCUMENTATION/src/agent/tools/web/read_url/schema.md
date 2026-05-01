## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON Schema object defining the input parameters for the web URL reading tool. The schema specifies required fields and optional configuration options for fetching content.

**Parameters:**
- (This method takes no arguments as it is an instance method returning metadata.)

**Returns:**
A `serde_json::Value` containing the object schema with properties: `url` (required string), `use_jina_reader` (optional boolean), and `max_chars` (optional integer).

**Example:**
```rs
let reader = WebUrlReader::new();
let json_schema = reader.schema();
// Resulting JSON structure:
// { "type": "object", "properties": { ... }, "required": ["url"] }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ReadUrlTool](ReadUrlTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
