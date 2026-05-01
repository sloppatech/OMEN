## sqlite_insert_plan

**Syntax:**
```rs
fn sqlite_insert_plan(db_path: &std::path::Path, p: &SelfModPlan) -> anyhow::Result<()>
```

**Description:**
Executes an `INSERT OR UPDATE` statement to persist a `SelfModPlan` into the SQLite database at the specified path. This function ensures that if a plan with the same `plan_id` exists, all its mutable fields are updated atomically with the new values provided in the input object.

**Parameters:**
- `db_path` — A reference to the file system path where the SQLite database resides.
- `p` — A reference to the `SelfModPlan` struct containing the plan data (ID, session ID, timestamps, hashes, and JSON payloads) to be inserted or updated.

**Returns:**
Result indicating success; returns an error if the database connection fails, initialization fails, or the SQL execution encounters a constraint violation.

**Example:**
```rs
let plan = SelfModPlan { /* ... initialize fields ... */ };
sqlite_insert_plan(&Path::new("/data/inventory.db"), &plan)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlan](SelfModPlan.md)
- [sqlite_init](sqlite_init.md)
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
