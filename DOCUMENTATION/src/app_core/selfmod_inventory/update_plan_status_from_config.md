## update_plan_status_from_config

**Syntax:**
```rs
pub async fn update_plan_status_from_config(
    config: &Config,
    plan_id: &str,
    status: &str,
    apply_json: &str,
) -> anyhow::Result<()>
```

**Description:**
Updates the status of a specific inventory plan by delegating to the configured storage backend (SQLite or Postgres). It ensures string conversion and handles database connections asynchronously based on the `config` settings.

**Parameters:**
- `config` — The application configuration containing storage backend details and connection parameters.
- `plan_id` — The unique identifier of the plan to be updated.
- `status` — The new status value to assign to the plan.
- `apply_json` — JSON string containing the data or context required for the update operation.

**Returns:**
A result indicating success or failure; returns `Ok(())` on successful update, or an error from `anyhow::Result<()>` if the database operation fails or connection parameters are invalid.

**Example:**
```rs
let config = Config::default();
update_plan_status_from_config(&config, "plan-123", "active", r#"{"key": "value"}"#).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sqlite_update_plan_status](sqlite_update_plan_status.md)
- [postgres_init](postgres_init.md)
- [postgres_update_plan_status](postgres_update_plan_status.md)
- [SelfModPlan](SelfModPlan.md)
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
