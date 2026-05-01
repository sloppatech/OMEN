use crate::config::Config;

#[derive(Clone, Debug)]
pub struct SelfModPlan {
    pub plan_id: String,
    pub session_id: String,
    pub created_at_rfc3339: String,
    pub scp_hash: String,
    pub intent_json: String,
    pub changes_json: String,
    pub impact_json: String,
    pub validation_json: String,
    pub status: String,     // planned | applied | rolled_back
    pub apply_json: String, // {} for planned
}

#[derive(Clone, Debug)]
pub struct SessionLastSelfModPlan {
    pub session_id: String,
    pub plan_id: String,
    pub updated_at_rfc3339: String,
}

pub async fn init_from_config(config: &Config) -> anyhow::Result<()> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            tokio::task::spawn_blocking(move || {
                let conn = rusqlite::Connection::open(db_path)?;
                sqlite_init(&conn)?;
                Ok::<_, anyhow::Error>(())
            })
            .await??;
            Ok(())
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            Ok(())
        }
    }
}

pub async fn insert_plan_from_config(config: &Config, p: &SelfModPlan) -> anyhow::Result<()> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let p = p.clone();
            tokio::task::spawn_blocking(move || sqlite_insert_plan(&db_path, &p)).await??;
            Ok(())
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_insert_plan(&client, &schema, p).await?;
            Ok(())
        }
    }
}

pub async fn get_plan_from_config(
    config: &Config,
    plan_id: &str,
) -> anyhow::Result<Option<SelfModPlan>> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let plan_id = plan_id.to_string();
            let out =
                tokio::task::spawn_blocking(move || sqlite_get_plan(&db_path, &plan_id)).await??;
            Ok(out)
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_get_plan(&client, &schema, plan_id).await
        }
    }
}

pub async fn set_session_last_plan_from_config(
    config: &Config,
    rec: &SessionLastSelfModPlan,
) -> anyhow::Result<()> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let rec = rec.clone();
            tokio::task::spawn_blocking(move || sqlite_set_session_last_plan(&db_path, &rec))
                .await??;
            Ok(())
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_set_session_last_plan(&client, &schema, rec).await?;
            Ok(())
        }
    }
}

pub async fn get_session_last_plan_from_config(
    config: &Config,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastSelfModPlan>> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let session_id = session_id.to_string();
            let out = tokio::task::spawn_blocking(move || {
                sqlite_get_session_last_plan(&db_path, &session_id)
            })
            .await??;
            Ok(out)
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_get_session_last_plan(&client, &schema, session_id).await
        }
    }
}

pub async fn update_plan_status_from_config(
    config: &Config,
    plan_id: &str,
    status: &str,
    apply_json: &str,
) -> anyhow::Result<()> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let plan_id = plan_id.to_string();
            let status = status.to_string();
            let apply_json = apply_json.to_string();
            tokio::task::spawn_blocking(move || {
                sqlite_update_plan_status(&db_path, &plan_id, &status, &apply_json)
            })
            .await??;
            Ok(())
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_update_plan_status(&client, &schema, plan_id, status, apply_json).await?;
            Ok(())
        }
    }
}

fn sqlite_init(conn: &rusqlite::Connection) -> anyhow::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS selfmod_plans (
            plan_id TEXT PRIMARY KEY,
            session_id TEXT NOT NULL,
            created_at TEXT NOT NULL,
            scp_hash TEXT NOT NULL,
            intent_json TEXT NOT NULL,
            changes_json TEXT NOT NULL,
            impact_json TEXT NOT NULL,
            validation_json TEXT NOT NULL,
            status TEXT NOT NULL,
            apply_json TEXT NOT NULL
        )",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS selfmod_plans_created_idx ON selfmod_plans (created_at DESC)",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS session_last_selfmod_plan (
            session_id TEXT PRIMARY KEY,
            plan_id TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;
    Ok(())
}

fn sqlite_insert_plan(db_path: &std::path::Path, p: &SelfModPlan) -> anyhow::Result<()> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    conn.execute(
        "INSERT INTO selfmod_plans (plan_id, session_id, created_at, scp_hash, intent_json, changes_json, impact_json, validation_json, status, apply_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(plan_id) DO UPDATE SET
            session_id=excluded.session_id,
            created_at=excluded.created_at,
            scp_hash=excluded.scp_hash,
            intent_json=excluded.intent_json,
            changes_json=excluded.changes_json,
            impact_json=excluded.impact_json,
            validation_json=excluded.validation_json,
            status=excluded.status,
            apply_json=excluded.apply_json",
        rusqlite::params![
            p.plan_id,
            p.session_id,
            p.created_at_rfc3339,
            p.scp_hash,
            p.intent_json,
            p.changes_json,
            p.impact_json,
            p.validation_json,
            p.status,
            p.apply_json,
        ],
    )?;
    Ok(())
}

fn sqlite_get_plan(
    db_path: &std::path::Path,
    plan_id: &str,
) -> anyhow::Result<Option<SelfModPlan>> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    let mut st = conn.prepare(
        "SELECT plan_id, session_id, created_at, scp_hash, intent_json, changes_json, impact_json, validation_json, status, apply_json
         FROM selfmod_plans WHERE plan_id=?1",
    )?;
    let mut rows = st.query([plan_id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    Ok(Some(SelfModPlan {
        plan_id: row.get(0)?,
        session_id: row.get(1)?,
        created_at_rfc3339: row.get(2)?,
        scp_hash: row.get(3)?,
        intent_json: row.get(4)?,
        changes_json: row.get(5)?,
        impact_json: row.get(6)?,
        validation_json: row.get(7)?,
        status: row.get(8)?,
        apply_json: row.get(9)?,
    }))
}

fn sqlite_set_session_last_plan(
    db_path: &std::path::Path,
    rec: &SessionLastSelfModPlan,
) -> anyhow::Result<()> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    conn.execute(
        "INSERT INTO session_last_selfmod_plan (session_id, plan_id, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(session_id) DO UPDATE SET
            plan_id=excluded.plan_id,
            updated_at=excluded.updated_at",
        rusqlite::params![rec.session_id, rec.plan_id, rec.updated_at_rfc3339],
    )?;
    Ok(())
}

fn sqlite_get_session_last_plan(
    db_path: &std::path::Path,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastSelfModPlan>> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    let mut st = conn.prepare(
        "SELECT session_id, plan_id, updated_at FROM session_last_selfmod_plan WHERE session_id=?1",
    )?;
    let mut rows = st.query([session_id])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    Ok(Some(SessionLastSelfModPlan {
        session_id: row.get(0)?,
        plan_id: row.get(1)?,
        updated_at_rfc3339: row.get(2)?,
    }))
}

fn sqlite_update_plan_status(
    db_path: &std::path::Path,
    plan_id: &str,
    status: &str,
    apply_json: &str,
) -> anyhow::Result<()> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    let changed = conn.execute(
        "UPDATE selfmod_plans SET status=?2, apply_json=?3 WHERE plan_id=?1",
        rusqlite::params![plan_id, status, apply_json],
    )?;
    if changed == 0 {
        anyhow::bail!("Unknown plan_id: {}", plan_id);
    }
    Ok(())
}

async fn postgres_init(client: &tokio_postgres::Client, schema: &str) -> anyhow::Result<()> {
    client
        .execute(
            &format!(
                r#"CREATE TABLE IF NOT EXISTS "{}".selfmod_plans (
                    plan_id TEXT PRIMARY KEY,
                    session_id TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    scp_hash TEXT NOT NULL,
                    intent_json TEXT NOT NULL,
                    changes_json TEXT NOT NULL,
                    impact_json TEXT NOT NULL,
                    validation_json TEXT NOT NULL,
                    status TEXT NOT NULL,
                    apply_json TEXT NOT NULL
                )"#,
                schema
            ),
            &[],
        )
        .await?;
    client
        .execute(
            &format!(
                r#"CREATE INDEX IF NOT EXISTS selfmod_plans_created_idx
                   ON "{}".selfmod_plans (created_at DESC)"#,
                schema
            ),
            &[],
        )
        .await?;
    client
        .execute(
            &format!(
                r#"CREATE TABLE IF NOT EXISTS "{}".session_last_selfmod_plan (
                    session_id TEXT PRIMARY KEY,
                    plan_id TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )"#,
                schema
            ),
            &[],
        )
        .await?;
    Ok(())
}

async fn postgres_insert_plan(
    client: &tokio_postgres::Client,
    schema: &str,
    p: &SelfModPlan,
) -> anyhow::Result<()> {
    client
        .execute(
            &format!(
                r#"INSERT INTO "{}".selfmod_plans
                   (plan_id, session_id, created_at, scp_hash, intent_json, changes_json, impact_json, validation_json, status, apply_json)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
                   ON CONFLICT(plan_id) DO UPDATE SET
                     session_id=excluded.session_id,
                     created_at=excluded.created_at,
                     scp_hash=excluded.scp_hash,
                     intent_json=excluded.intent_json,
                     changes_json=excluded.changes_json,
                     impact_json=excluded.impact_json,
                     validation_json=excluded.validation_json,
                     status=excluded.status,
                     apply_json=excluded.apply_json"#,
                schema
            ),
            &[
                &p.plan_id,
                &p.session_id,
                &p.created_at_rfc3339,
                &p.scp_hash,
                &p.intent_json,
                &p.changes_json,
                &p.impact_json,
                &p.validation_json,
                &p.status,
                &p.apply_json,
            ],
        )
        .await?;
    Ok(())
}

async fn postgres_get_plan(
    client: &tokio_postgres::Client,
    schema: &str,
    plan_id: &str,
) -> anyhow::Result<Option<SelfModPlan>> {
    let rows = client
        .query(
            &format!(
                r#"SELECT plan_id, session_id, created_at, scp_hash, intent_json, changes_json, impact_json, validation_json, status, apply_json
                   FROM "{}".selfmod_plans WHERE plan_id=$1"#,
                schema
            ),
            &[&plan_id],
        )
        .await?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(None);
    };
    Ok(Some(SelfModPlan {
        plan_id: row.get(0),
        session_id: row.get(1),
        created_at_rfc3339: row.get(2),
        scp_hash: row.get(3),
        intent_json: row.get(4),
        changes_json: row.get(5),
        impact_json: row.get(6),
        validation_json: row.get(7),
        status: row.get(8),
        apply_json: row.get(9),
    }))
}

async fn postgres_set_session_last_plan(
    client: &tokio_postgres::Client,
    schema: &str,
    rec: &SessionLastSelfModPlan,
) -> anyhow::Result<()> {
    client
        .execute(
            &format!(
                r#"INSERT INTO "{}".session_last_selfmod_plan (session_id, plan_id, updated_at)
                   VALUES ($1,$2,$3)
                   ON CONFLICT(session_id) DO UPDATE SET
                     plan_id=excluded.plan_id,
                     updated_at=excluded.updated_at"#,
                schema
            ),
            &[&rec.session_id, &rec.plan_id, &rec.updated_at_rfc3339],
        )
        .await?;
    Ok(())
}

async fn postgres_get_session_last_plan(
    client: &tokio_postgres::Client,
    schema: &str,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastSelfModPlan>> {
    let rows = client
        .query(
            &format!(
                r#"SELECT session_id, plan_id, updated_at
                   FROM "{}".session_last_selfmod_plan WHERE session_id=$1"#,
                schema
            ),
            &[&session_id],
        )
        .await?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(None);
    };
    Ok(Some(SessionLastSelfModPlan {
        session_id: row.get(0),
        plan_id: row.get(1),
        updated_at_rfc3339: row.get(2),
    }))
}

async fn postgres_update_plan_status(
    client: &tokio_postgres::Client,
    schema: &str,
    plan_id: &str,
    status: &str,
    apply_json: &str,
) -> anyhow::Result<()> {
    let changed = client
        .execute(
            &format!(
                r#"UPDATE "{}".selfmod_plans SET status=$2, apply_json=$3 WHERE plan_id=$1"#,
                schema
            ),
            &[&plan_id, &status, &apply_json],
        )
        .await?;
    if changed == 0 {
        anyhow::bail!("Unknown plan_id: {}", plan_id);
    }
    Ok(())
}
