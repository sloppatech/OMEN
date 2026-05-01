## sqlite_init

**Syntax:**
```rs
fn sqlite_init(conn: &rusqlite::Connection) -> anyhow::Result<()>
```

**Description:**
Initializes the SQLite database schema by creating the `selfmod_plans` and `session_last_selfmod_plan` tables if they do not already exist, along with an index for efficient retrieval of plans sorted by creation time.

**Parameters:**
- `conn` — A reference to an open `rusqlite::Connection` used to execute the schema initialization commands.

**Returns:**
An empty result (`Ok(())`) on success or an error describing the failure (e.g., permission denied, disk full) wrapped in `anyhow::Result`.

**Example:**
```rs
// Assuming 'db' is a valid rusqlite::Connection handle
sqlite_init(&db)?; 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlan](SelfModPlan.md)
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
- [update_plan_status_from_config](update_plan_status_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
