## postgres_insert_plan

**Syntax:**
```rs
async fn postgres_insert_plan(client: &tokio_postgres::Client, schema: &str, p: &SelfModPlan) -> anyhow::Result<()>
```

**Description:**
Executes an upsert operation to insert or update a `SelfModPlan` record in the specified PostgreSQL schema. It stores plan metadata and various JSON payloads (intent, changes, impact, validation, apply) while resolving conflicts on the `plan_id`.

**Parameters:**
- `client` — The active Tokio Postgres database client connection used to execute the query.
- `schema` — The name of the database schema where the `selfmod_plans` table resides.
- `p` — A reference to the `SelfModPlan` struct containing the data fields to be inserted or updated.

**Returns:**
Result indicating success (`Ok`) or failure (`Err`) of the database operation.

**Example:**
```rs
let client = tokio_postgres::connect("host=localhost", ClientConfig::default()).await?;
postgres_insert_plan(&client, "public", &plan).await?;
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
