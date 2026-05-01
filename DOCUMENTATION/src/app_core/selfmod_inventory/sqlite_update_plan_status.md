## sqlite_update_plan_status

**Syntax:**
```rs
fn sqlite_update_plan_status(
    db_path: &std::path::Path,
    plan_id: &str,
    status: &str,
    apply_json: &str,
) -> anyhow::Result<()>;
```

**Description:**
Updates the `status` and `apply_json` fields for a specific plan within the Selfmod Inventory database. It returns an error if the provided `plan_id` does not exist in the table.

**Parameters:**
- `db_path` — Path to the SQLite database file.
- `plan_id` — The unique identifier of the plan to update.
- `status` — The new status string to assign to the plan.
- `apply_json` — JSON string representing the new apply configuration for the plan.

**Returns:**
`Ok(())` if the update was successful, or an `anyhow::Error` if the database connection fails, initialization fails, or no row matches the given `plan_id`.

**Example:**
```rs
let result = sqlite_update_plan_status(
    "/data/inventory.db",
    "prod-01",
    "deployed",
    r#"{"timeout": 30}"#
);
if let Err(e) = result {
    eprintln!("Failed to update plan: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sqlite_init](sqlite_init.md)
- [SelfModPlan](SelfModPlan.md)
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
