## tool_names_from_schemas

**Syntax:**
```rs
fn tool_names_from_schemas(schemas: &[serde_json::Value]) -> Vec<String>
```

**Description:**
Extracts all function names from a slice of JSON schema objects and returns them as a sorted vector of strings.

**Parameters:**
- `schemas` — A reference to a slice of `serde_json::Value`, where each value is expected to contain a function definition schema.

**Returns:**
A `Vec<String>` containing all unique and alphabetically sorted function names found across the input schemas.

**Example:**
```rs
let schemas = vec![
    json!({"function": {"name": "login"}}),
    json!({"function": {"name": "logout"}})
];
let names = tool_names_from_schemas(&schemas); // Returns ["login", "logout"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
