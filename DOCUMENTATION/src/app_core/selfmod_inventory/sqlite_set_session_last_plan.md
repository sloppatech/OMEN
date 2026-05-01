## sqlite_set_session_last_plan

**Syntax:**
```rs
fn sqlite_set_session_last_plan(db_path: &std::path::Path, rec: &SessionLastSelfModPlan) -> anyhow::Result<()>
```

**Description:**
Stores or updates the last self-modification plan for a specific session in the SQLite database at `db_path`. This function ensures that the most recent `plan_id` and timestamp are recorded for the given `session_id`, inserting a new row if it does not exist or updating the existing one.

**Parameters:**
- `db_path` — The file path to the SQLite database connection.
- `rec` — A reference to a `SessionLastSelfModPlan` record containing the session ID, plan ID, and updated timestamp.

**Returns:**
An empty result (`Ok(())`) on success or an error describing the failure (e.g., database open or execution errors).

**Example:**
```rs
// Usage example assuming rec is a valid SessionLastSelfModPlan instance
sqlite_set_session_last_plan(&PathBuf::from("inventory.db"), &rec)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [sqlite_init](sqlite_init.md)
- [SelfModPlan](SelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
