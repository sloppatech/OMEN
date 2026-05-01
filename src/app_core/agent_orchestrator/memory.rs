use crate::agent::session::Session;
use crate::app_core::interfaces::DomainError;
use crate::config::Config;
use crate::llm::Message;
use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;

pub(super) async fn promote_working_memory_to_episodic(
    config: &Config,
) -> Result<usize, DomainError> {
    if !config.memory.enabled {
        return Ok(0);
    }
    match config.storage.backend {
        crate::config::StorageBackend::Postgres => {
            let (client, schema) = crate::agent::tools::pg_connect(config)
                .await
                .map_err(|e| DomainError::Fatal(e.to_string()))?;
            let sql = format!(
                r#"UPDATE "{}".memory_items SET tier='episodic' WHERE tier='working'"#,
                schema
            );
            let changed = client
                .execute(&sql, &[])
                .await
                .map_err(|e| DomainError::Fatal(e.to_string()))?;
            Ok(changed as usize)
        }
        crate::config::StorageBackend::Sqlite => {
            let mut dbs: Vec<std::path::PathBuf> = Vec::new();
            if let Ok(p) = crate::paths::memory_db_file() {
                dbs.push(p);
            }
            if let Ok(p) = crate::paths::project_memory_db_file_for_cwd() {
                dbs.push(p);
            }
            let changed = tokio::task::spawn_blocking(move || -> Result<usize, DomainError> {
                let mut total_changed = 0usize;
                for db in dbs {
                    if let Some(parent) = db.parent() {
                        let _ = crate::paths::ensure_dir(parent);
                    }
                    let conn = crate::memory::open_db(&db)
                        .map_err(|e| DomainError::Fatal(e.to_string()))?;
                    let n = crate::memory::promote_tier(
                        &conn,
                        crate::memory::MemoryTier::Working,
                        crate::memory::MemoryTier::Episodic,
                    )
                    .map_err(|e| DomainError::Fatal(e.to_string()))?;
                    total_changed += n;
                }
                Ok(total_changed)
            })
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))??;
            Ok(changed)
        }
    }
}

pub(super) async fn record_assistant_if_nonempty(
    session: &Arc<TokioMutex<Session>>,
    text: String,
) -> Option<Message> {
    if text.trim().is_empty() {
        return None;
    }
    // Store the assistant message in session history for future context, but do not
    // publish a second UI-facing message; chunks already updated state.
    let mut guard = session.lock().await;
    Some(guard.record_assistant_message(text))
}
