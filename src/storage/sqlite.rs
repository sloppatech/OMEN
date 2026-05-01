#[allow(dead_code)]
use crate::app_core::interfaces::{DomainError, StorageRepo};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Arc;
use tokio::task;

use crate::llm::Message;
use crate::storage::Storage;

pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStorage {
    pub fn new(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        // ... (Keep existing new implementation)
        let conn = Connection::open(path)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                created_at DATETIME NOT NULL,
                model TEXT,
                summary TEXT,
                summary_updated_at DATETIME
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                tool_calls TEXT,
                tool_call_id TEXT,
                name TEXT,
                timestamp DATETIME NOT NULL,
                FOREIGN KEY(session_id) REFERENCES sessions(id)
            )",
            [],
        )?;

        let _ = conn.execute("ALTER TABLE sessions ADD COLUMN summary TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE sessions ADD COLUMN summary_updated_at DATETIME",
            [],
        );
        let _ = conn.execute("ALTER TABLE sessions ADD COLUMN model TEXT", []);

        // Phase 4: SCP inventory (DB-backed; avoids filesystem scanning for context packages).
        let _ = conn.execute(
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
        );
        let _ = conn.execute(
            "CREATE INDEX IF NOT EXISTS scp_artifacts_generated_idx ON scp_artifacts (generated_at DESC)",
            [],
        );
        let _ = conn.execute(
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
        );

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }
}

#[async_trait]
impl StorageRepo for SqliteStorage {
    async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError> {
        let conn = Arc::clone(&self.conn);
        let name = name.to_string();
        let model = model.to_string();
        task::spawn_blocking(move || -> Result<String, anyhow::Error> {
            let conn = conn.lock();
            let id = uuid::Uuid::new_v4().to_string();
            let now = Utc::now();
            conn.execute(
                "INSERT INTO sessions (id, name, created_at, model) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, now, model],
            )?;
            Ok(id)
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        let msg = msg.clone();
        task::spawn_blocking(move || -> Result<(), anyhow::Error> {
            let conn = conn.lock();
            let now = Utc::now();
            let tool_calls_json =
                msg.tool_calls.as_ref().map(|tc| serde_json::to_string(tc).unwrap_or_default());
            conn.execute(
                "INSERT INTO messages (session_id, role, content, tool_calls, tool_call_id, name, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    session_id,
                    msg.role,
                    msg.content,
                    tool_calls_json,
                    msg.tool_call_id,
                    msg.name,
                    now
                ],
            )?;
            Ok(())
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        task::spawn_blocking(move || -> Result<Vec<Message>, anyhow::Error> {
            let conn = conn.lock();
            let mut stmt = conn.prepare(
                "SELECT role, content, tool_calls, tool_call_id, name FROM messages WHERE session_id = ?1 ORDER BY timestamp ASC",
            )?;

            let rows = stmt.query_map(params![session_id], |row| {
                let tool_calls_json: Option<String> = row.get(2)?;
                let tool_calls = tool_calls_json.and_then(|s| serde_json::from_str(&s).ok());

                Ok(Message {
                    role: row.get(0)?,
                    content: row.get(1)?,
                    tool_calls,
                    tool_call_id: row.get(3)?,
                    name: row.get(4)?,
                })
            })?;

            let mut history = Vec::new();
            for row in rows {
                history.push(row?);
            }
            Ok(history)
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn list_sessions(
        &self,
    ) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>, DomainError> {
        let conn = Arc::clone(&self.conn);
        task::spawn_blocking(move || -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>, anyhow::Error> {
            let conn = conn.lock();
            let mut stmt =
                conn.prepare("SELECT id, name, created_at, model FROM sessions ORDER BY created_at DESC")?;
            let rows = stmt.query_map([], |row| {
                let id: String = row.get(0)?;
                let name: String = row.get(1)?;
                let model: Option<String> = row.get(3)?;
                let created_at: DateTime<Utc> = {
                    let raw: String = row.get(2)?;
                    DateTime::parse_from_rfc3339(&raw)
                        .map(|dt| dt.with_timezone(&Utc))
                        .or_else(|_| DateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M:%S%.f%:z")
                            .map(|dt| dt.with_timezone(&Utc)))
                        .or_else(|_| DateTime::parse_from_str(&raw, "%Y-%m-%dT%H:%M:%S%.fZ")
                            .map(|dt| dt.with_timezone(&Utc)))
                        .or_else(|_| raw.parse::<DateTime<Utc>>())
                        .unwrap_or_else(|_| Utc::now())
                };
                Ok((id, name, created_at, model))
            })?;
            let mut sessions = Vec::new();
            for row in rows {
                sessions.push(row?);
            }
            Ok(sessions)
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>, DomainError> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        task::spawn_blocking(move || -> Result<Option<String>, anyhow::Error> {
            let conn = conn.lock();
            let mut stmt = conn.prepare("SELECT summary FROM sessions WHERE id = ?1")?;
            let summary: Option<String> = stmt
                .query_row(params![session_id], |row| row.get(0))
                .optional()?;
            Ok(summary)
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn save_session_summary(
        &self,
        session_id: &str,
        summary: &str,
    ) -> Result<(), DomainError> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        let summary = summary.to_string();
        task::spawn_blocking(move || -> Result<(), anyhow::Error> {
            let conn = conn.lock();
            let now = Utc::now();
            conn.execute(
                "UPDATE sessions SET summary = ?2, summary_updated_at = ?3 WHERE id = ?1",
                params![session_id, summary, now],
            )?;
            Ok(())
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn delete_session(&self, session_id: &str) -> Result<(), DomainError> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        task::spawn_blocking(move || -> Result<(), anyhow::Error> {
            let conn = conn.lock();
            conn.execute(
                "DELETE FROM messages WHERE session_id = ?1",
                params![session_id],
            )?;
            conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
            Ok(())
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        let name = name.to_string();
        task::spawn_blocking(move || -> Result<(), anyhow::Error> {
            let conn = conn.lock();
            conn.execute(
                "UPDATE sessions SET name = ?2 WHERE id = ?1",
                params![session_id, name],
            )?;
            Ok(())
        })
        .await
        .map_err(|e| anyhow::anyhow!(e))?
        .map_err(|e| DomainError::Fatal(e.to_string()))
    }
}

#[cfg(test)]
#[path = "sqlite_tests/mod.rs"]
mod tests;

#[async_trait]
impl Storage for SqliteStorage {
    async fn create_session(&self, name: &str, model: &str) -> anyhow::Result<String> {
        let conn = Arc::clone(&self.conn);
        let name = name.to_string();
        let model = model.to_string();
        task::spawn_blocking(move || -> anyhow::Result<String> {
            let conn = conn.lock();
            let id = uuid::Uuid::new_v4().to_string();
            let now = Utc::now();
            conn.execute(
                "INSERT INTO sessions (id, name, created_at, model) VALUES (?1, ?2, ?3, ?4)",
                params![id, name, now, model],
            )?;
            Ok(id)
        })
        .await?
    }

    async fn save_message(&self, session_id: &str, msg: &Message) -> anyhow::Result<()> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        let msg = msg.clone();
        task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            let now = Utc::now();
            let tool_calls_json =
                msg.tool_calls.as_ref().map(|tc| serde_json::to_string(tc).unwrap_or_default());
            conn.execute(
                "INSERT INTO messages (session_id, role, content, tool_calls, tool_call_id, name, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    session_id,
                    msg.role,
                    msg.content,
                    tool_calls_json,
                    msg.tool_call_id,
                    msg.name,
                    now
                ],
            )?;
            Ok(())
        })
        .await?
    }

    async fn load_session_history(&self, session_id: &str) -> anyhow::Result<Vec<Message>> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        task::spawn_blocking(move || -> anyhow::Result<Vec<Message>> {
            let conn = conn.lock();
            let mut stmt = conn.prepare(
                "SELECT role, content, tool_calls, tool_call_id, name FROM messages WHERE session_id = ?1 ORDER BY timestamp ASC",
            )?;

            let rows = stmt.query_map(params![session_id], |row| {
                let tool_calls_json: Option<String> = row.get(2)?;
                let tool_calls = tool_calls_json.and_then(|s| serde_json::from_str(&s).ok());

                Ok(Message {
                    role: row.get(0)?,
                    content: row.get(1)?,
                    tool_calls,
                    tool_call_id: row.get(3)?,
                    name: row.get(4)?,
                })
            })?;

            let mut history = Vec::new();
            for row in rows {
                history.push(row?);
            }
            Ok(history)
        })
        .await?
    }

    async fn list_sessions(
        &self,
    ) -> anyhow::Result<Vec<(String, String, DateTime<Utc>, Option<String>)>> {
        let conn = Arc::clone(&self.conn);
        task::spawn_blocking(
            move || -> anyhow::Result<Vec<(String, String, DateTime<Utc>, Option<String>)>> {
                let conn = conn.lock();
                let mut stmt = conn.prepare(
                    "SELECT id, name, created_at, model FROM sessions ORDER BY created_at DESC",
                )?;
                let rows = stmt.query_map([], |row| {
                    let id: String = row.get(0)?;
                    let name: String = row.get(1)?;
                    let model: Option<String> = row.get(3)?;

                    let created_at: DateTime<Utc> = {
                        let raw: String = row.get(2)?;
                        DateTime::parse_from_rfc3339(&raw)
                            .map(|dt| dt.with_timezone(&Utc))
                            .or_else(|_| {
                                DateTime::parse_from_str(&raw, "%Y-%m-%d %H:%M:%S%.f%:z")
                                    .map(|dt| dt.with_timezone(&Utc))
                            })
                            .or_else(|_| {
                                DateTime::parse_from_str(&raw, "%Y-%m-%dT%H:%M:%S%.fZ")
                                    .map(|dt| dt.with_timezone(&Utc))
                            })
                            .or_else(|_| raw.parse::<DateTime<Utc>>())
                            .unwrap_or_else(|_| Utc::now())
                    };

                    Ok((id, name, created_at, model))
                })?;

                let mut sessions = Vec::new();
                for row in rows {
                    sessions.push(row?);
                }
                Ok(sessions)
            },
        )
        .await?
    }

    async fn load_session_summary(&self, session_id: &str) -> anyhow::Result<Option<String>> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        task::spawn_blocking(move || -> anyhow::Result<Option<String>> {
            let conn = conn.lock();
            let mut stmt = conn.prepare("SELECT summary FROM sessions WHERE id = ?1")?;
            let summary: Option<String> = stmt
                .query_row(params![session_id], |row| row.get(0))
                .optional()?;
            Ok(summary)
        })
        .await?
    }

    async fn save_session_summary(&self, session_id: &str, summary: &str) -> anyhow::Result<()> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        let summary = summary.to_string();
        task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            let now = Utc::now();
            conn.execute(
                "UPDATE sessions SET summary = ?2, summary_updated_at = ?3 WHERE id = ?1",
                params![session_id, summary, now],
            )?;
            Ok(())
        })
        .await?
    }

    async fn delete_session(&self, session_id: &str) -> anyhow::Result<()> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            conn.execute(
                "DELETE FROM messages WHERE session_id = ?1",
                params![session_id],
            )?;
            conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
            Ok(())
        })
        .await?
    }

    async fn rename_session(&self, session_id: &str, name: &str) -> anyhow::Result<()> {
        let conn = Arc::clone(&self.conn);
        let session_id = session_id.to_string();
        let name = name.to_string();
        task::spawn_blocking(move || -> anyhow::Result<()> {
            let conn = conn.lock();
            conn.execute(
                "UPDATE sessions SET name = ?2 WHERE id = ?1",
                params![session_id, name],
            )?;
            Ok(())
        })
        .await?
    }
}
