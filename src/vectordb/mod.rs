use anyhow::Result;
use serde::Deserialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use uuid::Uuid;

use crate::config::VectorDbConfig;
use crate::llm::openai_compat::OpenAiCompatClient;

#[derive(Debug, Clone)]
pub struct MemoryHit {
    pub score: f32,
    pub text: String,
    pub role: Option<String>,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GenericHit {
    pub score: f32,
    pub text: String,
    pub payload: serde_json::Value,
}

#[derive(Clone)]
pub struct VectorDb {
    cfg: VectorDbConfig,
    llm: OpenAiCompatClient,
    http: reqwest::Client,
    /// Set to true once we've resolved and confirmed the embedding model.
    embed_loaded: Arc<AtomicBool>,
    /// The exact model ID to pass to /v1/embeddings, resolved on first use.
    resolved_embed_model: Arc<Mutex<Option<String>>>,
}

impl VectorDb {
    pub fn new(cfg: VectorDbConfig, llm: OpenAiCompatClient) -> Self {
        Self {
            cfg,
            llm,
            http: reqwest::Client::new(),
            embed_loaded: Arc::new(AtomicBool::new(false)),
            resolved_embed_model: Arc::new(Mutex::new(None)),
        }
    }

    /// Returns the resolved embedding model ID (cached after first call).
    fn embed_model_id(&self) -> String {
        self.resolved_embed_model
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(|| self.cfg.embedding_model.clone())
    }

    /// Checks whether the configured embedding model is already loaded in LM Studio.
    /// If so, caches the exact model ID and skips the load call.
    /// If not, loads it with the configured context_length.
    /// Non-fatal: failures are ignored so embeddings are still attempted.
    async fn ensure_embed_model_loaded(&self) {
        if self.embed_loaded.load(Ordering::Relaxed) {
            return;
        }

        let configured = self.cfg.embedding_model.to_lowercase();

        // Check what LM Studio already has loaded.
        if let Ok(models) = self.llm.list_models_full().await {
            for m in &models {
                let mid = m.id.to_lowercase();
                if mid.contains(&configured) || configured.contains(&mid) {
                    // Already loaded — use the exact ID LM Studio reported.
                    if let Ok(mut guard) = self.resolved_embed_model.lock() {
                        *guard = Some(m.id.clone());
                    }
                    self.embed_loaded.store(true, Ordering::Relaxed);
                    return;
                }
            }
        }

        // Not loaded yet — ask LM Studio to load it.
        let _ = self
            .llm
            .load_model_with_context(&self.cfg.embedding_model, self.cfg.embedding_context_length)
            .await;
        // Fall back to the configured name for the embeddings call.
        if let Ok(mut guard) = self.resolved_embed_model.lock() {
            *guard = Some(self.cfg.embedding_model.clone());
        }
        self.embed_loaded.store(true, Ordering::Relaxed);
    }

    fn collection_url(&self) -> String {
        format!(
            "{}/collections/{}",
            self.cfg.qdrant_url.trim_end_matches('/'),
            self.cfg.collection
        )
    }

    async fn ensure_collection(&self, vector_dim: usize) -> Result<()> {
        let url = self.collection_url();
        let res = self.http.get(&url).send().await?;
        if res.status().is_success() {
            return Ok(());
        }

        // Create collection (ignore "already exists" races)
        let create_body = serde_json::json!({
            "vectors": {
                "size": vector_dim,
                "distance": "Cosine"
            }
        });
        let res = self.http.put(&url).json(&create_body).send().await?;
        let status = res.status();
        if status.is_success() || status.as_u16() == 409 {
            Ok(())
        } else {
            let text = res.text().await.unwrap_or_default();
            Err(anyhow::anyhow!(
                "Qdrant create collection failed: HTTP {}: {}",
                status,
                text
            ))
        }
    }

    pub async fn health_check(&self) -> bool {
        let url = format!("{}/healthz", self.cfg.qdrant_url);
        self.http
            .get(&url)
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }

    fn qdrant_point_id(key: &str) -> String {
        // Qdrant point IDs must be either an unsigned integer or a UUID.
        // Use deterministic UUIDv5 for idempotent upserts.
        Uuid::new_v5(&Uuid::NAMESPACE_URL, key.trim().as_bytes()).to_string()
    }

    fn point_id_for_payload(text: &str, payload: &serde_json::Value) -> String {
        let stable = payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if stable.trim().is_empty() {
            Self::qdrant_point_id(text)
        } else {
            Self::qdrant_point_id(stable)
        }
    }

    pub async fn upsert_text(&self, session_id: &str, role: &str, text: &str) -> Result<()> {
        if !self.cfg.enabled {
            return Ok(());
        }
        let trimmed = text.trim();
        if trimmed.is_empty() || trimmed.len() < self.cfg.min_upsert_length {
            return Ok(());
        }

        self.ensure_embed_model_loaded().await;
        let embedding = self.llm.embeddings(&self.embed_model_id(), text).await?;
        self.ensure_collection(embedding.len()).await?;

        let key = format!("chat:{}:{}:{}", session_id, role, text.trim());
        let point_id = Self::qdrant_point_id(&key);
        let url = format!("{}/points?wait=true", self.collection_url());
        let body = serde_json::json!({
            "points": [{
                "id": point_id,
                "vector": embedding,
                "payload": {
                    "text": text,
                    "role": role,
                    "session_id": session_id,
                    "source": "chat"
                }
            }]
        });

        let res = self.http.put(&url).json(&body).send().await?;
        let status = res.status();
        if status.is_success() {
            Ok(())
        } else {
            let text = res.text().await.unwrap_or_default();
            Err(anyhow::anyhow!(
                "Qdrant upsert failed: HTTP {}: {}",
                status,
                text
            ))
        }
    }

    pub async fn upsert_payload(&self, text: &str, payload: serde_json::Value) -> Result<()> {
        if !self.cfg.enabled {
            return Ok(());
        }
        let trimmed = text.trim();
        if trimmed.is_empty() || trimmed.len() < self.cfg.min_upsert_length {
            return Ok(());
        }

        self.ensure_embed_model_loaded().await;
        let embedding = self.llm.embeddings(&self.embed_model_id(), text).await?;
        self.ensure_collection(embedding.len()).await?;

        let point_id = Self::point_id_for_payload(text, &payload);
        let url = format!("{}/points?wait=true", self.collection_url());
        let body = serde_json::json!({
            "points": [{
                "id": point_id,
                "vector": embedding,
                "payload": payload
            }]
        });

        let res = self.http.put(&url).json(&body).send().await?;
        let status = res.status();
        if status.is_success() {
            Ok(())
        } else {
            let text = res.text().await.unwrap_or_default();
            Err(anyhow::anyhow!(
                "Qdrant upsert failed: HTTP {}: {}",
                status,
                text
            ))
        }
    }

    pub async fn search(&self, query: &str) -> Result<Vec<MemoryHit>> {
        if !self.cfg.enabled {
            return Ok(Vec::new());
        }
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }

        self.ensure_embed_model_loaded().await;
        let embedding = self.llm.embeddings(&self.embed_model_id(), query).await?;
        self.ensure_collection(embedding.len()).await?;

        let url = format!("{}/points/search", self.collection_url());
        let body = serde_json::json!({
            "vector": embedding,
            "limit": self.cfg.top_k,
            "with_payload": true,
            "filter": {
                "must": [{
                    "key": "source",
                    "match": { "value": "chat" }
                }]
            }
        });

        let res = self.http.post(&url).json(&body).send().await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Qdrant search failed: HTTP {}: {}",
                status,
                text
            ));
        }

        let body: SearchResponse = res.json().await?;
        let mut hits = Vec::new();
        for item in body.result {
            if let Some(payload) = item.payload {
                if let Some(text) = payload.text {
                    hits.push(MemoryHit {
                        score: item.score.unwrap_or(0.0),
                        text,
                        role: payload.role,
                        session_id: payload.session_id,
                    });
                }
            }
        }
        Ok(hits)
    }

    pub async fn search_generic(
        &self,
        query: &str,
        limit: usize,
        filter: Option<serde_json::Value>,
    ) -> Result<Vec<GenericHit>> {
        if !self.cfg.enabled {
            return Ok(Vec::new());
        }
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }

        self.ensure_embed_model_loaded().await;
        let embedding = self.llm.embeddings(&self.embed_model_id(), query).await?;
        self.ensure_collection(embedding.len()).await?;

        let url = format!("{}/points/search", self.collection_url());
        let mut body = serde_json::json!({
            "vector": embedding,
            "limit": limit.clamp(1, 50),
            "with_payload": true
        });
        if let Some(f) = filter {
            body["filter"] = f;
        }

        let res = self.http.post(&url).json(&body).send().await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "Qdrant search failed: HTTP {}: {}",
                status,
                text
            ));
        }

        let body: SearchResponseGeneric = res.json().await?;
        let mut hits = Vec::new();
        for item in body.result {
            let score = item.score.unwrap_or(0.0);
            let payload = item.payload.unwrap_or(serde_json::json!({}));
            let text = payload
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            hits.push(GenericHit {
                score,
                text,
                payload,
            });
        }
        Ok(hits)
    }

    pub fn render_context_snippets(&self, hits: &[MemoryHit]) -> String {
        if hits.is_empty() {
            return String::new();
        }

        let mut out = String::new();
        out.push_str("Relevant past context (vector search):\n");
        for (i, h) in hits.iter().take(self.cfg.top_k).enumerate() {
            let role = h.role.as_deref().unwrap_or("unknown");
            let sid = h.session_id.as_deref().unwrap_or("unknown");
            let mut snippet = h.text.trim().replace('\n', " ");
            if snippet.len() > 240 {
                snippet.truncate(240);
                snippet.push_str("…");
            }
            out.push_str(&format!(
                "{}. [{} | {} | {:.3}] {}\n",
                i + 1,
                sid,
                role,
                h.score,
                snippet
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::VectorDb;
    use uuid::Uuid;

    #[test]
    fn point_id_uses_payload_id_when_present() {
        let payload = serde_json::json!({"id":"docs:global:fpc:rtl/sysutils.html:0","text":"A"});
        let id1 = VectorDb::point_id_for_payload("some text", &payload);
        let id2 = VectorDb::point_id_for_payload("different text", &payload);
        assert_eq!(id1, id2);
        assert!(Uuid::parse_str(&id1).is_ok());
    }

    #[test]
    fn point_id_falls_back_to_text_when_id_missing() {
        let payload = serde_json::json!({"source":"docs","text":"A"});
        let id1 = VectorDb::point_id_for_payload("same", &payload);
        let id2 = VectorDb::point_id_for_payload("same", &payload);
        assert_eq!(id1, id2);
        let id3 = VectorDb::point_id_for_payload("different", &payload);
        assert_ne!(id1, id3);
        assert!(Uuid::parse_str(&id1).is_ok());
        assert!(Uuid::parse_str(&id3).is_ok());
    }
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    #[serde(default)]
    result: Vec<SearchResult>,
}

#[derive(Debug, Deserialize)]
struct SearchResponseGeneric {
    #[serde(default)]
    result: Vec<SearchResultGeneric>,
}

#[derive(Debug, Deserialize)]
struct SearchResult {
    #[serde(default)]
    score: Option<f32>,
    #[serde(default)]
    payload: Option<Payload>,
}

#[derive(Debug, Deserialize)]
struct SearchResultGeneric {
    #[serde(default)]
    score: Option<f32>,
    #[serde(default)]
    payload: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Payload {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    session_id: Option<String>,
}
