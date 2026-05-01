## postgres_set_session_last_plan

**Syntax:**
```rs
async fn postgres_set_session_last_plan(
    client: &tokio_postgres::Client,
    schema: &str,
    rec: &SessionLastSelfModPlan,
) -> anyhow::Result<()>
```

**Description:**
Executes an upsert operation to record the latest self-modification plan for a specific session within the specified database schema. It inserts new records or updates existing ones based on `session_id`, ensuring the `plan_id` and `updated_at` timestamp are kept current.

**Parameters:**
- `client` — A reference to an active Tokio PostgreSQL client used to execute the SQL command.
- `schema` — The name of the database schema containing the target table.
- `rec` — A reference to a `SessionLastSelfModPlan` struct containing the session identifier, plan identifier, and update timestamp.

**Returns:**
An `anyhow::Result<()>` indicating success or failure of the upsert operation.

**Example:**
```rs
// Usage within an async function
postgres_set_session_last_plan(&client, "inventory", &plan_record).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [SelfModPlan](SelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
- [update_plan_status_from_config](update_plan_status_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
