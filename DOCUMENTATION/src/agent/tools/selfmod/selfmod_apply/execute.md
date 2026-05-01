## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Applies a predefined self-modification plan by validating file states, writing atomic changes, and running optional validation commands. It supports `inplace` and `git_worktree` strategies with configurable validation modes and automatic rollback on failure.

**Parameters:**
- `args` — A JSON object containing the execution parameters:
  - `plan_id`: The unique identifier of the plan to apply (required).
  - `strategy`: Apply method (`"inplace"` or `"git_worktree"`), defaults to config setting.
  - `validation_mode`: Run validation strategy (`"auto"` or `"full_only"`), defaulting to `"auto"`.
  - `include_warnings`: Boolean flag to include warning diagnostics in error reports, defaulting to `false`.
- `security` — A reference to the security configuration used for path and command validation.
- `config` — A reference to the global application configuration, including defaults and inventory state.

**Returns:**
A string describing the outcome: a success message with elapsed time if applied, or an error message detailing diagnostics and rollback status if validation failed.

**Example:**
```rs
// Example usage in an async context
let result = tool.execute(
    serde_json::json!({ "plan_id": "deploy-001", "strategy": "inplace" }),
    &security_config,
    &config
).await;

match result {
    Ok(msg) => println!("Success: {}", msg),
    Err(e) => eprintln!("Failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
- [atomic_write](atomic_write.md)
- [tail](tail.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
