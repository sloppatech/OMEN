## postgres_init

**Syntax:**
```rs
async fn postgres_init(client: &tokio_postgres::Client, schema: &str) -> anyhow::Result<()>
```

**Description:**
Initializes the database schema by creating necessary tables and indices for managing self-modifying plans and session state. It ensures `selfmod_plans` and `session_last_selfmod_plan` exist within the specified schema before returning.

**Parameters:**
- `client` — A reference to an active PostgreSQL client connection used to execute SQL commands.
- `schema` — The name of the database schema where tables will be created or verified.

**Returns:**
- `anyhow::Result<()>` — Ok on successful initialization; error if table creation fails due to permissions, connection issues, or invalid schema names.

**Example:**
```rs
let client = /* ... obtained from pool ... */;
postgres_init(&client, "selfmod_db").await?;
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
