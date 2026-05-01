use crate::config::Config;
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScpArtifact {
    pub hash: String,
    pub representation: String,
    pub output_path: String,
    pub generated_at_rfc3339: String,
    pub item_count: i64,
    pub total_tokens_est: Option<i64>,
    pub source: String, // "context_pipeline" | "tool_call" | "cli"
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionLastScp {
    pub session_id: String,
    pub scp_hash: String,
    pub updated_at_rfc3339: String,
    pub representation: String,
    pub file_count: i64,
    pub supplement_blocks: i64,
    pub plan_json: String,
}

pub fn parse_scp_build_output(output: &str) -> Option<(String, Option<String>, Option<i64>)> {
    // Expected:
    // SCP built: <hash>
    // Saved to: <path>
    // Items: <n>
    let mut hash: Option<String> = None;
    let mut path: Option<String> = None;
    let mut items: Option<i64> = None;
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("SCP built: ") {
            let v = rest.trim();
            if !v.is_empty() {
                hash = Some(v.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("Saved to: ") {
            let v = rest.trim();
            if !v.is_empty() {
                path = Some(v.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("Items: ") {
            let v = rest.trim();
            if let Ok(n) = v.parse::<i64>() {
                items = Some(n);
            }
        }
    }
    hash.map(|h| (h, path, items))
}

pub async fn upsert_artifact_from_config(
    config: &Config,
    artifact: &ScpArtifact,
) -> anyhow::Result<()> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let artifact = artifact.clone();
            tokio::task::spawn_blocking(move || sqlite_upsert_artifact(&db_path, &artifact))
                .await??;
            Ok(())
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_upsert_artifact(&client, &schema, artifact).await
        }
    }
}

pub async fn set_session_last_scp_from_config(
    config: &Config,
    record: &SessionLastScp,
) -> anyhow::Result<()> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let record = record.clone();
            tokio::task::spawn_blocking(move || sqlite_set_session_last_scp(&db_path, &record))
                .await??;
            Ok(())
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_set_session_last_scp(&client, &schema, record).await
        }
    }
}

pub async fn get_session_last_scp_from_config(
    config: &Config,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastScp>> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let sid = session_id.to_string();
            let out =
                tokio::task::spawn_blocking(move || sqlite_get_session_last_scp(&db_path, &sid))
                    .await??;
            Ok(out)
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_get_session_last_scp(&client, &schema, session_id).await
        }
    }
}

pub async fn list_artifacts_from_config(
    config: &Config,
    limit: usize,
) -> anyhow::Result<Vec<ScpArtifact>> {
    match config.storage.backend {
        crate::config::StorageBackend::Sqlite => {
            let db_path = crate::paths::sqlite_storage_db_path(config)?;
            let lim = limit.clamp(1, 500);
            let out =
                tokio::task::spawn_blocking(move || sqlite_list_artifacts(&db_path, lim)).await??;
            Ok(out)
        }
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config).await?;
            postgres_init(&client, &schema).await?;
            postgres_list_artifacts(&client, &schema, limit).await
        }
    }
}

fn sqlite_init(conn: &rusqlite::Connection) -> anyhow::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS scp_artifacts (
            hash TEXT PRIMARY KEY,
            representation TEXT NOT NULL,
            output_path TEXT NOT NULL,
            generated_at TEXT NOT NULL,
            item_count INTEGER NOT NULL,
            total_tokens_est INTEGER,
            source TEXT NOT NULL
        )",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS scp_artifacts_generated_idx ON scp_artifacts (generated_at DESC)",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS session_last_scp (
            session_id TEXT PRIMARY KEY,
            scp_hash TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            representation TEXT NOT NULL,
            file_count INTEGER NOT NULL,
            supplement_blocks INTEGER NOT NULL,
            plan_json TEXT NOT NULL
        )",
        [],
    )?;
    Ok(())
}

pub fn sqlite_upsert_artifact(db_path: &std::path::Path, a: &ScpArtifact) -> anyhow::Result<()> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    conn.execute(
        "INSERT INTO scp_artifacts (hash, representation, output_path, generated_at, item_count, total_tokens_est, source)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(hash) DO UPDATE SET
            representation=excluded.representation,
            output_path=excluded.output_path,
            generated_at=excluded.generated_at,
            item_count=excluded.item_count,
            total_tokens_est=excluded.total_tokens_est,
            source=excluded.source",
        rusqlite::params![
            a.hash,
            a.representation,
            a.output_path,
            a.generated_at_rfc3339,
            a.item_count,
            a.total_tokens_est,
            a.source
        ],
    )?;
    Ok(())
}

pub fn sqlite_set_session_last_scp(
    db_path: &std::path::Path,
    r: &SessionLastScp,
) -> anyhow::Result<()> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    conn.execute(
        "INSERT INTO session_last_scp (session_id, scp_hash, updated_at, representation, file_count, supplement_blocks, plan_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(session_id) DO UPDATE SET
            scp_hash=excluded.scp_hash,
            updated_at=excluded.updated_at,
            representation=excluded.representation,
            file_count=excluded.file_count,
            supplement_blocks=excluded.supplement_blocks,
            plan_json=excluded.plan_json",
        rusqlite::params![
            r.session_id,
            r.scp_hash,
            r.updated_at_rfc3339,
            r.representation,
            r.file_count,
            r.supplement_blocks,
            r.plan_json
        ],
    )?;
    Ok(())
}

pub fn sqlite_get_session_last_scp(
    db_path: &std::path::Path,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastScp>> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    let mut stmt = conn.prepare(
        "SELECT session_id, scp_hash, updated_at, representation, file_count, supplement_blocks, plan_json
         FROM session_last_scp WHERE session_id = ?1",
    )?;
    let row = stmt
        .query_row([session_id], |r| {
            Ok(SessionLastScp {
                session_id: r.get(0)?,
                scp_hash: r.get(1)?,
                updated_at_rfc3339: r.get(2)?,
                representation: r.get(3)?,
                file_count: r.get(4)?,
                supplement_blocks: r.get(5)?,
                plan_json: r.get(6)?,
            })
        })
        .optional()?;
    Ok(row)
}

pub fn sqlite_list_artifacts(
    db_path: &std::path::Path,
    limit: usize,
) -> anyhow::Result<Vec<ScpArtifact>> {
    let conn = rusqlite::Connection::open(db_path)?;
    sqlite_init(&conn)?;
    let mut stmt = conn.prepare(
        "SELECT hash, representation, output_path, generated_at, item_count, total_tokens_est, source
         FROM scp_artifacts ORDER BY generated_at DESC LIMIT ?1",
    )?;
    let mut rows = stmt.query([limit as i64])?;
    let mut out: Vec<ScpArtifact> = Vec::new();
    while let Some(r) = rows.next()? {
        out.push(ScpArtifact {
            hash: r.get(0)?,
            representation: r.get(1)?,
            output_path: r.get(2)?,
            generated_at_rfc3339: r.get(3)?,
            item_count: r.get(4)?,
            total_tokens_est: r.get(5)?,
            source: r.get(6)?,
        });
    }
    Ok(out)
}

async fn postgres_init(client: &tokio_postgres::Client, schema: &str) -> anyhow::Result<()> {
    validate_ident(schema)?;
    client
        .execute(&format!(r#"CREATE SCHEMA IF NOT EXISTS "{}""#, schema), &[])
        .await?;
    client
        .execute(
            &format!(
                r#"CREATE TABLE IF NOT EXISTS "{}".scp_artifacts (
                    hash TEXT PRIMARY KEY,
                    representation TEXT NOT NULL,
                    output_path TEXT NOT NULL,
                    generated_at TIMESTAMPTZ NOT NULL,
                    item_count BIGINT NOT NULL,
                    total_tokens_est BIGINT,
                    source TEXT NOT NULL
                )"#,
                schema
            ),
            &[],
        )
        .await?;
    client
        .execute(
            &format!(
                r#"CREATE INDEX IF NOT EXISTS scp_artifacts_generated_idx ON "{}".scp_artifacts (generated_at DESC)"#,
                schema
            ),
            &[],
        )
        .await?;
    client
        .execute(
            &format!(
                r#"CREATE TABLE IF NOT EXISTS "{}".session_last_scp (
                    session_id TEXT PRIMARY KEY,
                    scp_hash TEXT NOT NULL,
                    updated_at TIMESTAMPTZ NOT NULL,
                    representation TEXT NOT NULL,
                    file_count BIGINT NOT NULL,
                    supplement_blocks BIGINT NOT NULL,
                    plan_json TEXT NOT NULL
                )"#,
                schema
            ),
            &[],
        )
        .await?;
    Ok(())
}

async fn postgres_upsert_artifact(
    client: &tokio_postgres::Client,
    schema: &str,
    a: &ScpArtifact,
) -> anyhow::Result<()> {
    let stmt = client
        .prepare(&format!(
            r#"
            INSERT INTO "{schema}".scp_artifacts(hash, representation, output_path, generated_at, item_count, total_tokens_est, source)
            VALUES ($1,$2,$3,$4,$5,$6,$7)
            ON CONFLICT(hash) DO UPDATE SET
                representation=EXCLUDED.representation,
                output_path=EXCLUDED.output_path,
                generated_at=EXCLUDED.generated_at,
                item_count=EXCLUDED.item_count,
                total_tokens_est=EXCLUDED.total_tokens_est,
                source=EXCLUDED.source
            "#
        ))
        .await?;
    let generated_at = chrono::DateTime::parse_from_rfc3339(&a.generated_at_rfc3339)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    client
        .execute(
            &stmt,
            &[
                &a.hash,
                &a.representation,
                &a.output_path,
                &generated_at,
                &a.item_count,
                &a.total_tokens_est,
                &a.source,
            ],
        )
        .await?;
    Ok(())
}

async fn postgres_set_session_last_scp(
    client: &tokio_postgres::Client,
    schema: &str,
    r: &SessionLastScp,
) -> anyhow::Result<()> {
    let stmt = client
        .prepare(&format!(
            r#"
            INSERT INTO "{schema}".session_last_scp(session_id, scp_hash, updated_at, representation, file_count, supplement_blocks, plan_json)
            VALUES ($1,$2,$3,$4,$5,$6,$7)
            ON CONFLICT(session_id) DO UPDATE SET
                scp_hash=EXCLUDED.scp_hash,
                updated_at=EXCLUDED.updated_at,
                representation=EXCLUDED.representation,
                file_count=EXCLUDED.file_count,
                supplement_blocks=EXCLUDED.supplement_blocks,
                plan_json=EXCLUDED.plan_json
            "#
        ))
        .await?;
    let updated_at = chrono::DateTime::parse_from_rfc3339(&r.updated_at_rfc3339)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    client
        .execute(
            &stmt,
            &[
                &r.session_id,
                &r.scp_hash,
                &updated_at,
                &r.representation,
                &r.file_count,
                &r.supplement_blocks,
                &r.plan_json,
            ],
        )
        .await?;
    Ok(())
}

async fn postgres_get_session_last_scp(
    client: &tokio_postgres::Client,
    schema: &str,
    session_id: &str,
) -> anyhow::Result<Option<SessionLastScp>> {
    let stmt = client
        .prepare(&format!(
            r#"SELECT session_id, scp_hash, updated_at, representation, file_count, supplement_blocks, plan_json
               FROM "{schema}".session_last_scp WHERE session_id = $1"#
        ))
        .await?;
    let row = client.query_opt(&stmt, &[&session_id]).await?;
    let Some(r) = row else { return Ok(None) };
    Ok(Some(SessionLastScp {
        session_id: r.get::<_, String>(0),
        scp_hash: r.get::<_, String>(1),
        updated_at_rfc3339: r.get::<_, chrono::DateTime<chrono::Utc>>(2).to_rfc3339(),
        representation: r.get::<_, String>(3),
        file_count: r.get::<_, i64>(4),
        supplement_blocks: r.get::<_, i64>(5),
        plan_json: r.get::<_, String>(6),
    }))
}

async fn postgres_list_artifacts(
    client: &tokio_postgres::Client,
    schema: &str,
    limit: usize,
) -> anyhow::Result<Vec<ScpArtifact>> {
    let limit = limit.clamp(1, 500) as i64;
    let stmt = client
        .prepare(&format!(
            r#"SELECT hash, representation, output_path, generated_at, item_count, total_tokens_est, source
               FROM "{schema}".scp_artifacts ORDER BY generated_at DESC LIMIT $1"#
        ))
        .await?;
    let rows = client.query(&stmt, &[&limit]).await?;
    let mut out: Vec<ScpArtifact> = Vec::new();
    for r in rows {
        out.push(ScpArtifact {
            hash: r.get(0),
            representation: r.get(1),
            output_path: r.get(2),
            generated_at_rfc3339: r.get::<_, chrono::DateTime<chrono::Utc>>(3).to_rfc3339(),
            item_count: r.get::<_, i64>(4),
            total_tokens_est: r.get::<_, Option<i64>>(5),
            source: r.get(6),
        });
    }
    Ok(out)
}

fn validate_ident(ident: &str) -> anyhow::Result<()> {
    if ident.is_empty() {
        return Err(anyhow::anyhow!("invalid identifier: empty"));
    }
    if !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(anyhow::anyhow!("invalid identifier: {}", ident));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_scp_build_output_extracts_fields() {
        let out = "SCP built: abc123\nSaved to: /tmp/SCP/abc123.json\nItems: 7\n";
        let (h, p, n) = parse_scp_build_output(out).unwrap();
        assert_eq!(h, "abc123");
        assert_eq!(p.as_deref(), Some("/tmp/SCP/abc123.json"));
        assert_eq!(n, Some(7));
    }

    #[test]
    fn sqlite_roundtrip_artifact_and_last_scp() {
        let db = std::env::temp_dir().join(format!("omen_scp_inv_{}.db", uuid::Uuid::new_v4()));
        let a = ScpArtifact {
            hash: "h".to_string(),
            representation: "code".to_string(),
            output_path: "/tmp/h.json".to_string(),
            generated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
            item_count: 3,
            total_tokens_est: Some(123),
            source: "tool_call".to_string(),
        };
        sqlite_upsert_artifact(&db, &a).unwrap();

        let items = sqlite_list_artifacts(&db, 10).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].hash, "h");

        let r = SessionLastScp {
            session_id: "s".to_string(),
            scp_hash: "h".to_string(),
            updated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
            representation: "code".to_string(),
            file_count: 3,
            supplement_blocks: 1,
            plan_json: "{\"items\":[]}".to_string(),
        };
        sqlite_set_session_last_scp(&db, &r).unwrap();
        let got = sqlite_get_session_last_scp(&db, "s").unwrap().unwrap();
        assert_eq!(got.scp_hash, "h");
        assert_eq!(got.plan_json, "{\"items\":[]}");
    }
}
