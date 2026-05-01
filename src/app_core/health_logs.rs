use crate::app_core::interfaces::{DomainError, HealthLogRepo};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::path::PathBuf;
use tokio::io::AsyncBufReadExt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditLogLine {
    pub timestamp: String,
    pub category: String,
    pub entry: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuditLogLineRaw {
    pub timestamp: String,
    pub category: String,
    pub entry: Value,
}

pub struct FsHealthLogRepo {
    pub audit_path: PathBuf,
}

#[async_trait::async_trait]
impl HealthLogRepo for FsHealthLogRepo {
    async fn tail_audit_log(&self, max_lines: usize) -> Result<Vec<AuditLogLine>, DomainError> {
        let max_lines = max_lines.max(1);

        let file = match tokio::fs::File::open(&self.audit_path).await {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Vec::new());
            }
            Err(e) => return Err(DomainError::Fatal(e.to_string())),
        };

        let mut reader = tokio::io::BufReader::new(file).lines();
        let mut buf: VecDeque<AuditLogLine> = VecDeque::with_capacity(max_lines);

        while let Some(line) = reader
            .next_line()
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?
        {
            let parsed = serde_json::from_str::<AuditLogLineRaw>(&line).ok();
            let Some(entry) = parsed else { continue };

            let entry_str = match &entry.entry {
                Value::String(s) => s.clone(),
                other => serde_json::to_string(other)
                    .unwrap_or_else(|_| "(unprintable entry)".to_string()),
            };

            let entry = AuditLogLine {
                timestamp: entry.timestamp,
                category: entry.category,
                entry: entry_str,
            };

            if buf.len() == max_lines {
                buf.pop_front();
            }
            buf.push_back(entry);
        }

        Ok(buf.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tail_audit_log_stringifies_structured_entries() {
        let path =
            std::env::temp_dir().join(format!("omen_audit_tail_{}.jsonl", uuid::Uuid::new_v4()));
        let payload = serde_json::json!({
            "timestamp": "t",
            "category": "selfmod",
            "entry": {
                "MoaSelectionCompleted": {
                    "report": {
                        "selected_index": 1
                    }
                }
            }
        });
        tokio::fs::write(&path, format!("{}\n", payload))
            .await
            .expect("write audit line");

        let repo = FsHealthLogRepo {
            audit_path: path.clone(),
        };
        let lines = repo.tail_audit_log(10).await.expect("tail audit");
        assert_eq!(lines.len(), 1);
        assert!(lines[0].entry.contains("MoaSelectionCompleted"));

        let _ = tokio::fs::remove_file(path).await;
    }
}
