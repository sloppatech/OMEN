## init_from_config

**Syntax:**
```rs
pub async fn init_from_config(config: &Config) -> anyhow::Result<()>
```

**Description:**
Initializes the storage backend based on the configuration provided, setting up either SQLite or PostgreSQL. It ensures the database schema is correctly initialized for the selected storage engine before proceeding.

**Parameters:**
- `config` — A reference to the `Config` struct containing application settings and storage backend selection.

**Returns:**
An `anyhow::Result<()>` indicating success or failure during initialization.

**Example:**
```rs
let config = Config::load_from_file("settings.toml")?;
init_from_config(&config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sqlite_init](sqlite_init.md)
- [postgres_init](postgres_init.md)
- [SelfModPlan](SelfModPlan.md)
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
