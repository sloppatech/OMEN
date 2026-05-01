## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns the JSON schema definition for the file write operation, specifying required parameters and their types. This schema is used to validate input arguments before executing the file write action.

**Parameters:**
- (None) — Method takes no arguments; it returns a `serde_json::Value` containing the schema object.

**Returns:**
A JSON object describing the expected structure: an object with required properties `path` and `content`, both of type string. The `description` fields explain that `path` can be absolute or relative, and `content` will overwrite existing file data.

**Example:**
```rs
// Example output from .schema()
{
  "type": "object",
  "properties": { 
    "path": { 
      "type": "string", 
      "description": "The path to the file to write..." 
    },
    "content": { 
      "type": "string", 
      "description": "The full content to write..." 
    }
  },
  "required": ["path", "content"]
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileWriteTool](FileWriteTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
