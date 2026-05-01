## set_session_last_plan_from_config

**Syntax:**
```rs
pub async fn set_session_last_plan_from_config(config: &Config, rec: &SessionLastSelfModPlan) -> anyhow::Result<()>
```

**Description:**
Asynchronously persists the given `SessionLastSelfModPlan` record to the configured storage backend. It automatically routes the operation to either SQLite or PostgreSQL based on the `config.storage.backend` setting.

**Parameters:**
- `config` — Reference to the application configuration, used to determine the storage backend and connection details.
- `rec` — The `SessionLastSelfModPlan` record containing session data to be stored.

**Returns:**
Result indicating success or failure of the persistence operation; returns an error if database connections fail or writes are rejected by either backend.

**Example:**
```rs
// Usage example: save current self-mod plan state for a user session
let config = load_config()?;
let last_plan = SessionLastSelfModPlan::from_current_state();
set_session_last_plan_from_config(&config, &last_plan).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [sqlite_set_session_last_plan](sqlite_set_session_last_plan.md)
- [postgres_init](postgres_init.md)
- [postgres_set_session_last_plan](postgres_set_session_last_plan.md)
- [SelfModPlan](SelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
