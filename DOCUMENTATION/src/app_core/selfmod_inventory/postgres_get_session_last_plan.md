## postgres_get_session_last_plan

**Syntax:**
```rs
async fn postgres_get_session_last_plan(
    client: &tokio_postgres::Client,
    schema: &str,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastSelfModPlan>>
```

**Description:**
Retrieves the last self-modification plan for a given session from the PostgreSQL database. Returns None if no matching record exists in the session_last_selfmod_plan table.

**Parameters:**
- `client` — tokio_postgres client connection used to query the database
- `schema` — Database schema name containing the session_last_selfmod_plan table
- `session_id` — Unique identifier of the session to query for its last plan

**Returns:**
Result containing an Option with SessionLastSelfModPlan (containing session_id, plan_id, and updated_at_rfc3339) if found, or None if no record exists. Returns error on database query failure.

**Example:**
```rs
let result = postgres_get_session_last_plan(&client, "inventory", "sess_123").await?;
if let Some(plan) = result {
    println!("Last plan: {}", plan.plan_id);
}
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
