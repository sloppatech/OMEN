## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Updates the status of a specific step within an active plan. It parses the provided arguments to identify the step and its new state (completed, skipped, or failed), then delegates the update logic to the internal plan manager.

**Parameters:**
- `args` — A JSON value containing:
  - `step_id` (`u64`) — The ID of the plan step to update.
  - `status` (`str`) — The new status; "skipped", "failed", or any other string (defaulting to "completed").
- `_security` — A reference to security configuration settings (unused in this method).
- `_config` — A reference to the general application configuration (unused in this method).

**Returns:**
A string containing either a success message from the plan advancement logic or an error description if no active plan exists or an invalid state transition occurs.

**Example:**
```rs
// Update step 5 as "skipped"
let result = execute(
    args: serde_json::json!({ 
        "step_id": 5, 
        "status": "skipped" 
    }),
    _security: &security_config,
    _config: &config
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AdvancePlanTool](AdvancePlanTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
