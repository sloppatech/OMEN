use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

#[derive(Clone)]
pub struct AuditLogger {
    sender: mpsc::Sender<AuditEntry>,
}

#[derive(Clone, Serialize)]
struct AuditEntry {
    timestamp: String,
    category: String,
    entry: Value,
}

impl AuditLogger {
    pub fn new(path: PathBuf) -> Self {
        let (sender, mut receiver) = mpsc::channel::<AuditEntry>(1024);

        tokio::spawn(async move {
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .await;

            if let Ok(mut f) = file {
                while let Some(entry) = receiver.recv().await {
                    if let Ok(line) = serde_json::to_string(&entry) {
                        let _ = f.write_all(format!("{}\n", line).as_bytes()).await;
                    }
                }
            }
        });

        Self { sender }
    }

    pub async fn log<T: Serialize>(&self, category: &str, entry: &T) {
        let value = serde_json::to_value(entry)
            .unwrap_or_else(|e| Value::String(format!("(serialize error: {})", e)));
        let audit_entry = AuditEntry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            category: category.to_string(),
            entry: value,
        };
        let _ = self.sender.send(audit_entry).await;
    }
}
