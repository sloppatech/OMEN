## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**  
Returns a JSON Schema describing the structure of self-modification plans, including intent, proposed changes (via search/replace, new content, or unified diffs), and diff configuration options.

**Parameters:**  
None.

**Returns:**  
A `serde_json::Value` containing a JSON object that defines the schema with required fields (`intent`, `changes`) and optional metadata fields for diff generation.

**Example:**
```rs
let plan_schema = agent.schema();
// Returns a structure like:
// {
//   "type": "object",
//   "properties": { ... },
//   "required": ["intent","changes"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlanTool](SelfModPlanTool.md)
- [is_rust_source_path](is_rust_source_path.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [ChangeRecord](ChangeRecord.md)
<!-- OMEN:SEE_ALSO:END -->
