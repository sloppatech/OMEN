## get_plan_from_config

**Syntax:**
```rs
pub async fn get_plan_from_config(config: &Config, plan_id: &str) -> anyhow::Result<Option<SelfModPlan>>
```

**Description:**
Asynchronously retrieves a `SelfModPlan` definition based on the provided configuration and plan identifier. The function delegates to either SQLite or PostgreSQL storage backends depending on the active configuration setting.

**Parameters:**
- `config` — A reference to the application `Config` containing connection details and backend settings.
- `plan_id` — The string identifier of the specific plan to retrieve.

**Returns:**
An asynchronous result containing an optional `SelfModPlan`. Returns `Some(plan)` if found, or `None` if no matching plan exists for the given ID.

**Example:**
```rs
// Retrieve a self-modification plan from the configured backend
let config = get_current_config();
match get_plan_from_config(&config, "daily_backup").await? {
    Some(plan) => println!("Found plan: {}", plan.name),
    None => println!("Plan not found"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlan](SelfModPlan.md)
- [sqlite_get_plan](sqlite_get_plan.md)
- [postgres_init](postgres_init.md)
- [postgres_get_plan](postgres_get_plan.md)
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
