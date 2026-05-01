## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON object describing the schema for step completion status. It defines required and optional fields along with their data types and constraints.

**Parameters:**
- None

**Returns:**
A `serde_json::Value` containing an object with:
- `"type"`: Always set to "object".
- `"properties"`: Includes `step_id` (integer, required) and `status` (string, optional, enum values: "completed", "skipped", "failed").
- `"required"`: A list containing only `["step_id"]`.

**Example:**
```rs
let json = plan_agent.schema();
// Result:
// {
//   "type": "object",
//   "properties": {
//     "step_id": { "type": "integer", "description": "The ID of the step that was just completed." },
//     "status": { "type": "string", "enum": ["completed", "skipped", "failed"], "description": "The final status of this step. Defaults to 'completed'." }
//   },
//   "required": ["step_id"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AdvancePlanTool](AdvancePlanTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
