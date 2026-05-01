## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the structure of an AI-generated plan, including required fields for a title and a list of steps. This schema ensures that generated plans contain at least one concrete action item within the steps array.

**Parameters:**
None (Instance method).

**Example:**
```rs
// Returns a Value equivalent to:
{
    "type": "object",
    "properties": {
        "title": { "type": "string" },
        "steps": { 
            "type": "array",
            "minItems": 1,
            "items": { "type": "object", "required": ["description"] }
        }
    },
    "required": ["title", "steps"]
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CreatePlanTool](CreatePlanTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
