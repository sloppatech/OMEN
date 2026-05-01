## postgres_get_plan

**Syntax:**
```rs
async fn postgres_get_plan(client: &tokio_postgres::Client, schema: &str, plan_id: &str) -> anyhow::Result<Option<SelfModPlan>>
```

**Description:**
Executes a SQL query to retrieve a specific self-modification plan record from the database based on its ID. Returns `Ok(Some(SelfModPlan))` if found, or `Ok(None)` if no matching record exists.

**Parameters:**
- `client` — The active Tokio PostgreSQL client connection used to execute the query.
- `schema` — The name of the database schema containing the `selfmod_plans` table.
- `plan_id` — The unique identifier string for the plan being requested.

**Returns:**
An `anyhow::Result<Option<SelfModPlan>>`. Resolves to an error if the database query fails, or returns a `Some(SelfModPlan)` struct populated with plan details (ID, session ID, timestamps, hashes, JSON blobs, and status) if found, otherwise `None`.

**Example:**
```rs
let result = postgres_get_plan(&client, "inventory", "plan-123").await?;
if let Some(plan) = result {
    println!("Found plan: {}", plan.plan_id);
} else {
    eprintln!("Plan not found");
}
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
