## sqlite_get_session_last_plan

**Syntax:**
```rs
fn sqlite_get_session_last_plan(
    db_path: &std::path::Path,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastSelfModPlan>>
```

**Description:**
Retrieves the most recent self-modification plan record for a specific session from the SQLite database. Returns `None` if no matching plan exists or an error if the database connection fails.

**Parameters:**
- `db_path` — The file system path to the SQLite database file.
- `session_id` — The unique identifier of the session to query.

**Returns:**
An `anyhow::Result` containing:
- `Some(SessionLastSelfModPlan)` if a record is found, populated with the session ID, plan ID, and update timestamp (RFC3339 format).
- `None` if no record exists for the provided session ID.

**Example:**
```rs
let result = sqlite_get_session_last_plan(&db_path, "session_123")?;
match result {
    Some(plan) => println!("Last plan: {}", plan.plan_id),
    None => println!("No recent plan found for this session"),
}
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
