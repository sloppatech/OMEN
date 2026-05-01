## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the structure of self-modification parameters for the agent. It specifies required and optional fields including plan identifiers, execution strategies, and validation modes.

**Parameters:**
This function takes no arguments.

**Returns:**
A `serde_json::Value` containing an object with keys: `type`, `properties`, and `required`. The schema defines `plan_id` (string, required), `strategy` (string: "inplace" or "git_worktree"), `validation_mode` (string: "auto" or "full_only"), and `include_warnings` (boolean).

**Example:**
```rs
// Resulting JSON structure:
/*
{
  "type": "object",
  "properties": {
    "plan_id": { "type": "string" },
    "strategy": { 
      "type": "string", 
      "description": "inplace | git_worktree..."
    },
    "validation_mode": { "type": "string", "description": "auto | full_only" },
    "include_warnings": { "type": "boolean" }
  },
  "required": ["plan_id"]
}
*/
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
- [atomic_write](atomic_write.md)
<!-- OMEN:SEE_ALSO:END -->
