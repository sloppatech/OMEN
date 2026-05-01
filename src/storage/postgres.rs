#[allow(dead_code)]
use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio_postgres::{Client, NoTls};

use crate::app_core::interfaces::{DomainError, StorageRepo};
use crate::llm::Message;
use crate::storage::Storage;

pub struct PostgresStorage {
    client: Arc<Client>,
    schema: String,
}

impl PostgresStorage {
    pub async fn connect(url: &str, schema: &str, connect_timeout_ms: u64) -> Result<Self> {
        validate_ident(schema)?;

        let (client, connection) = tokio::time::timeout(
            std::time::Duration::from_millis(connect_timeout_ms),
            tokio_postgres::connect(url, NoTls),
        )
        .await
        .map_err(|_| {
            anyhow::anyhow!("Postgres connect timeout after {}ms", connect_timeout_ms)
        })??;

        tokio::spawn(async move {
            let _ = connection.await;
        });

        let storage = Self {
            client: Arc::new(client),
            schema: schema.to_string(),
        };
        storage.init().await?;
        Ok(storage)
    }

    fn sessions_table(&self) -> String {
        format!("{}.sessions", self.schema)
    }

    fn messages_table(&self) -> String {
        format!("{}.messages", self.schema)
    }

    async fn init(&self) -> Result<()> {
        let schema = &self.schema;
        self.client
            .execute(&format!(r#"CREATE SCHEMA IF NOT EXISTS "{}""#, schema), &[])
            .await?;

        self.client
            .execute(
                &format!(
                    r#"CREATE TABLE IF NOT EXISTS {} (
                        id TEXT PRIMARY KEY,
                        name TEXT NOT NULL,
                        created_at TIMESTAMPTZ NOT NULL,
                        model TEXT
                    )"#,
                    self.sessions_table()
                ),
                &[],
            )
            .await?;

        // Session summary (MemGPT-style paging/eviction summary)
        let _ = self
            .client
            .execute(
                &format!(
                    r#"ALTER TABLE {} ADD COLUMN IF NOT EXISTS summary TEXT"#,
                    self.sessions_table()
                ),
                &[],
            )
            .await;
        let _ = self
            .client
            .execute(
                &format!(
                    r#"ALTER TABLE {} ADD COLUMN IF NOT EXISTS summary_updated_at TIMESTAMPTZ"#,
                    self.sessions_table()
                ),
                &[],
            )
            .await;

        self.client
            .execute(
                &format!(
                    r#"CREATE TABLE IF NOT EXISTS {} (
                        id BIGSERIAL PRIMARY KEY,
                        session_id TEXT NOT NULL REFERENCES {} (id) ON DELETE CASCADE,
                        role TEXT NOT NULL,
                        content TEXT NOT NULL,
                        tool_calls TEXT,
                        tool_call_id TEXT,
                        name TEXT,
                        timestamp TIMESTAMPTZ NOT NULL
                    )"#,
                    self.messages_table(),
                    self.sessions_table()
                ),
                &[],
            )
            .await?;

        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS messages_session_ts_idx ON {} (session_id, timestamp)"#,
                    self.messages_table()
                ),
                &[],
            )
            .await?;

        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS sessions_created_idx ON {} (created_at DESC)"#,
                    self.sessions_table()
                ),
                &[],
            )
            .await?;

        // Memory items (mem0-style tiers), stored per-user schema.
        self.client
            .execute(
                &format!(
                    r#"CREATE TABLE IF NOT EXISTS {}.memory_items (
                        id UUID PRIMARY KEY,
                        scope TEXT NOT NULL,
                        project_id TEXT NOT NULL DEFAULT '',
                        tier TEXT NOT NULL,
                        content TEXT NOT NULL,
                        tags JSONB NOT NULL DEFAULT '[]'::jsonb,
                        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
                    )"#,
                    schema
                ),
                &[],
            )
            .await?;
        let _ = self
            .client
            .execute(
                &format!(
                    r#"UPDATE {}.memory_items SET project_id='' WHERE project_id IS NULL"#,
                    schema
                ),
                &[],
            )
            .await;
        let _ = self
            .client
            .execute(
                &format!(
                    r#"ALTER TABLE {}.memory_items ALTER COLUMN project_id SET DEFAULT ''"#,
                    schema
                ),
                &[],
            )
            .await;
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS memory_items_scope_proj_idx ON {}.memory_items (scope, project_id)"#,
                    schema
                ),
                &[],
            )
            .await?;
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS memory_items_tier_idx ON {}.memory_items (tier)"#,
                    schema
                ),
                &[],
            )
            .await?;
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS memory_items_fts_idx ON {}.memory_items USING GIN (to_tsvector('simple', content))"#,
                    schema
                ),
                &[],
            )
            .await
            .ok();

        // Docs items (structured docs DB), stored per-user schema.
        self.client
            .execute(
                &format!(
                    r#"CREATE TABLE IF NOT EXISTS {}.docs_items (
                        id BIGSERIAL PRIMARY KEY,
                        scope TEXT NOT NULL,
                        project_id TEXT NOT NULL DEFAULT '',
                        crate TEXT NOT NULL,
                        path TEXT NOT NULL,
                        signature TEXT,
                        docs TEXT,
                        url TEXT,
                        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
                        UNIQUE(scope, project_id, crate, path)
                    )"#,
                    schema
                ),
                &[],
            )
            .await?;
        let _ = self
            .client
            .execute(
                &format!(
                    r#"UPDATE {}.docs_items SET project_id='' WHERE project_id IS NULL"#,
                    schema
                ),
                &[],
            )
            .await;
        let _ = self
            .client
            .execute(
                &format!(
                    r#"ALTER TABLE {}.docs_items ALTER COLUMN project_id SET DEFAULT ''"#,
                    schema
                ),
                &[],
            )
            .await;
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS docs_items_scope_proj_idx ON {}.docs_items (scope, project_id)"#,
                    schema
                ),
                &[],
            )
            .await?;
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS docs_items_crate_path_idx ON {}.docs_items (crate, path)"#,
                    schema
                ),
                &[],
            )
            .await?;
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS docs_items_fts_idx ON {}.docs_items USING GIN (to_tsvector('simple', coalesce(path,'') || ' ' || coalesce(signature,'') || ' ' || coalesce(docs,'')))"#,
                    schema
                ),
                &[],
            )
            .await
            .ok();

        // Phase 4: SCP inventory (DB-backed; avoids filesystem scanning for context packages).
        self.client
            .execute(
                &format!(
                    r#"CREATE TABLE IF NOT EXISTS {}.scp_artifacts (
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
        self.client
            .execute(
                &format!(
                    r#"CREATE INDEX IF NOT EXISTS scp_artifacts_generated_idx ON {}.scp_artifacts (generated_at DESC)"#,
                    schema
                ),
                &[],
            )
            .await?;
        self.client
            .execute(
                &format!(
                    r#"CREATE TABLE IF NOT EXISTS {}.session_last_scp (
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
}

#[async_trait]
impl Storage for PostgresStorage {
    async fn create_session(&self, name: &str, model: &str) -> Result<String> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();

        self.client
            .execute(
                &format!(
                    "INSERT INTO {} (id, name, created_at, model) VALUES ($1, $2, $3, $4)",
                    self.sessions_table()
                ),
                &[&id, &name, &now, &model],
            )
            .await?;

        Ok(id)
    }

    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<()> {
        let now = Utc::now();
        let tool_calls_json = msg
            .tool_calls
            .as_ref()
            .map(|tc| serde_json::to_string(tc).unwrap_or_default());

        self.client
            .execute(
                &format!(
                    "INSERT INTO {} (session_id, role, content, tool_calls, tool_call_id, name, timestamp) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                    self.messages_table()
                ),
                &[
                    &session_id,
                    &msg.role,
                    &msg.content,
                    &tool_calls_json,
                    &msg.tool_call_id,
                    &msg.name,
                    &now,
                ],
            )
            .await?;

        Ok(())
    }

    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>> {
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT role, content, tool_calls, tool_call_id, name FROM {} WHERE session_id = $1 ORDER BY timestamp ASC",
                    self.messages_table()
                ),
                &[&session_id],
            )
            .await?;

        let mut history = Vec::new();
        for row in rows {
            let role: String = row.get(0);
            let content: String = row.get(1);
            let tool_calls_json: Option<String> = row.get(2);
            let tool_call_id: Option<String> = row.get(3);
            let name: Option<String> = row.get(4);
            let tool_calls = tool_calls_json
                .as_ref()
                .and_then(|s| serde_json::from_str(s).ok());
            history.push(Message {
                role,
                content,
                tool_calls,
                tool_call_id,
                name,
            });
        }
        Ok(history)
    }

    async fn list_sessions(&self) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>> {
        let rows = self
            .client
            .query(
                &format!(
                    "SELECT id, name, created_at, model FROM {} ORDER BY created_at DESC",
                    self.sessions_table()
                ),
                &[],
            )
            .await?;

        let mut sessions = Vec::new();
        for row in rows {
            let id: String = row.get(0);
            let name: String = row.get(1);
            let created_at: DateTime<Utc> = row.get(2);
            let model: Option<String> = row.get(3);
            sessions.push((id, name, created_at, model));
        }
        Ok(sessions)
    }

    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>> {
        let row = self
            .client
            .query_opt(
                &format!(
                    "SELECT summary FROM {} WHERE id = $1",
                    self.sessions_table()
                ),
                &[&session_id],
            )
            .await?;
        Ok(row.and_then(|r| r.get::<_, Option<String>>(0)))
    }

    async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<()> {
        let now = Utc::now();
        self.client
            .execute(
                &format!(
                    "UPDATE {} SET summary = $2, summary_updated_at = $3 WHERE id = $1",
                    self.sessions_table()
                ),
                &[&session_id, &summary, &now],
            )
            .await?;
        Ok(())
    }

    async fn delete_session(&self, session_id: &str) -> Result<()> {
        self.client
            .execute(
                &format!(
                    "DELETE FROM {} WHERE session_id = $1",
                    self.messages_table()
                ),
                &[&session_id],
            )
            .await?;
        self.client
            .execute(
                &format!("DELETE FROM {} WHERE id = $1", self.sessions_table()),
                &[&session_id],
            )
            .await?;
        Ok(())
    }

    async fn rename_session(&self, session_id: &str, name: &str) -> Result<()> {
        self.client
            .execute(
                &format!(
                    "UPDATE {} SET name = $2 WHERE id = $1",
                    self.sessions_table()
                ),
                &[&session_id, &name],
            )
            .await?;
        Ok(())
    }
}

#[allow(dead_code)]
fn validate_ident(ident: &str) -> Result<()> {
    if ident.is_empty() {
        return Err(anyhow::anyhow!("Invalid schema name: empty"));
    }
    if !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(anyhow::anyhow!(
            "Invalid schema name '{}': only [a-zA-Z0-9_] allowed",
            ident
        ));
    }
    Ok(())
}

#[async_trait]
impl StorageRepo for PostgresStorage {
    async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError> {
        Storage::create_session(self, name, model)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError> {
        Storage::save_message(self, session_id, msg)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError> {
        Storage::load_session_history(self, session_id)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn list_sessions(
        &self,
    ) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>, DomainError> {
        Storage::list_sessions(self)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>, DomainError> {
        Storage::load_session_summary(self, session_id)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn save_session_summary(
        &self,
        session_id: &str,
        summary: &str,
    ) -> Result<(), DomainError> {
        Storage::save_session_summary(self, session_id, summary)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn delete_session(&self, session_id: &str) -> Result<(), DomainError> {
        Storage::delete_session(self, session_id)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
    async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError> {
        Storage::rename_session(self, session_id, name)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }
}
