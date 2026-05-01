## postgres_update_plan_status

**Syntax:**
```rs
async fn postgres_update_plan_status(
    client: &tokio_postgres::Client,
    schema: &str,
    plan_id: &str,
    status: &str,
    apply_json: &str,
) -> anyhow::Result<()>
```

**Description:**
Updates the `status` and `apply_json` fields for a specific plan within the `selfmod_plans` table. It returns an error if no row is found matching the provided `plan_id`.

**Parameters:**
- `client` — The Tokio PostgreSQL client used to execute the update query.
- `schema` — The database schema name containing the `selfmod_plans` table.
- `plan_id` — The unique identifier of the plan record to update.
- `status` — The new status string value to set.
- `apply_json` — The JSON content string to store in the `apply_json` column.

**Returns:**
Description of the return value (functions only). This function returns an empty result (`Ok(())`) on success. It returns a `Result` containing an error if the update affects zero rows, indicating that the specified `plan_id` does not exist.

**Example:**
```rs
postgres_update_plan_status(&client, "inventory", "plan_123", "active", "{\"key\":\"value\"}").await?;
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
