use crate::app_core::interfaces::{DomainError, LlmProvider};
#[allow(dead_code)]
use crate::config::{LlmConfig, LlmResolvedLoadConfig};
use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
mod types;
use types::{ChatRequest, EmbeddingsRequest, EmbeddingsResponse, ModelList};
pub use types::{Model, StreamChunk, StreamToolCall};

fn model_load_body(model_id: &str, load_config: &LlmResolvedLoadConfig) -> serde_json::Value {
    let mut body = serde_json::Map::new();
    body.insert("model".to_string(), serde_json::json!(model_id));
    body.insert(
        "context_length".to_string(),
        serde_json::json!(load_config.context_length),
    );
    body.insert(
        "offload_kv_cache_to_gpu".to_string(),
        serde_json::json!(load_config.kv_cache_offload),
    );

    if let Some(eval_batch_size) = load_config.eval_batch_size {
        body.insert(
            "eval_batch_size".to_string(),
            serde_json::json!(eval_batch_size),
        );
    }
    if let Some(flash_attention) = load_config.flash_attention {
        body.insert(
            "flash_attention".to_string(),
            serde_json::json!(flash_attention),
        );
    }
    if let Some(num_experts) = load_config.num_experts {
        body.insert("num_experts".to_string(), serde_json::json!(num_experts));
    }

    serde_json::Value::Object(body)
}

#[derive(Debug, Default)]
struct ControlTokenSanitizer {
    pending: String,
    suppress_channel: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ControlMarker {
    Channel,
    Start,
    Constrain,
    Other,
}

impl ControlTokenSanitizer {
    fn push(&mut self, chunk: &str) -> String {
        self.pending.push_str(chunk);
        self.drain(false)
    }

    fn finish(&mut self) -> String {
        self.drain(true)
    }

    fn drain(&mut self, flush: bool) -> String {
        let input = std::mem::take(&mut self.pending);
        let mut output = String::new();
        let mut pos = 0;

        while pos < input.len() {
            let Some(marker_start) = find_next_control_marker(&input, pos) else {
                let safe_end = if flush {
                    input.len()
                } else {
                    safe_control_prefix_end(&input, pos)
                };
                if safe_end > pos && !self.suppress_channel {
                    output.push_str(&input[pos..safe_end]);
                }
                if safe_end < input.len() {
                    self.pending.push_str(&input[safe_end..]);
                }
                return output;
            };

            if marker_start > pos && !self.suppress_channel {
                output.push_str(&input[pos..marker_start]);
            }

            let Some((marker_end, marker_kind)) = read_control_marker(&input, marker_start) else {
                if !flush {
                    self.pending.push_str(&input[marker_start..]);
                }
                return output;
            };

            let mut next = marker_end;
            match marker_kind {
                ControlMarker::Channel => {
                    if !flush && next == input.len() {
                        self.pending.push_str(&input[marker_start..]);
                        return output;
                    }
                    if let Some((label, consumed)) = read_inline_label(&input[next..]) {
                        if !flush && next + consumed == input.len() {
                            self.pending.push_str(&input[marker_start..]);
                            return output;
                        }
                        self.suppress_channel = is_hidden_channel(label);
                        next += consumed;
                        next += consume_inline_whitespace(&input[next..]);
                    }
                }
                ControlMarker::Start | ControlMarker::Constrain => {
                    if !flush && next == input.len() {
                        self.pending.push_str(&input[marker_start..]);
                        return output;
                    }
                    if let Some((_label, consumed)) = read_inline_label(&input[next..]) {
                        if !flush && next + consumed == input.len() {
                            self.pending.push_str(&input[marker_start..]);
                            return output;
                        }
                        next += consumed;
                        next += consume_inline_whitespace(&input[next..]);
                    }
                }
                ControlMarker::Other => {}
            }

            pos = next;
        }

        output
    }
}

fn find_next_control_marker(input: &str, start: usize) -> Option<usize> {
    [
        "<|",
        "<start_",
        "<end_",
        "<turn|>",
        "<tool|>",
        "<tool_call|>",
        "<tool_response>",
        "<tool_response|>",
        "<escape>",
        "<bos>",
        "<eos>",
    ]
    .iter()
    .filter_map(|prefix| input[start..].find(prefix).map(|idx| start + idx))
    .min()
}

fn safe_control_prefix_end(input: &str, start: usize) -> usize {
    let rest = &input[start..];
    let mut hold = 0;
    for prefix in [
        "<|",
        "<start_",
        "<end_",
        "<turn|>",
        "<tool|>",
        "<tool_call|>",
        "<tool_response>",
        "<tool_response|>",
        "<escape>",
        "<bos>",
        "<eos>",
    ] {
        let max = prefix.len().min(rest.len());
        for len in 1..=max {
            if rest.ends_with(&prefix[..len]) {
                hold = hold.max(len);
            }
        }
    }
    input.len() - hold
}

fn read_control_marker(input: &str, start: usize) -> Option<(usize, ControlMarker)> {
    if input[start..].starts_with("<bos>") {
        return Some((start + "<bos>".len(), ControlMarker::Other));
    }
    if input[start..].starts_with("<eos>") {
        return Some((start + "<eos>".len(), ControlMarker::Other));
    }

    let close = input[start..].find('>')?;
    let end = start + close + 1;
    let token = &input[start..end];
    let kind = match token {
        "<|channel|>" | "<|channel>" => ControlMarker::Channel,
        "<|start|>" | "<|turn>" | "<start_of_turn>" => ControlMarker::Start,
        "<|constrain|>" | "<|constrain>" => ControlMarker::Constrain,
        _ => ControlMarker::Other,
    };
    Some((end, kind))
}

fn read_inline_label(input: &str) -> Option<(&str, usize)> {
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return None;
    }

    let mut label_start = 0;
    if bytes[0] == b'_' {
        label_start = 1;
    }

    let mut end = label_start;
    while end < bytes.len() && is_inline_label_char(bytes[end]) {
        end += 1;
    }

    if end == label_start {
        if label_start == 1 {
            return Some(("", 1));
        }
        return None;
    }

    Some((&input[label_start..end], end))
}

fn is_inline_label_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn is_hidden_channel(label: &str) -> bool {
    matches!(
        label.to_ascii_lowercase().as_str(),
        "analysis" | "thought" | "reasoning"
    )
}

fn consume_inline_whitespace(input: &str) -> usize {
    input
        .bytes()
        .take_while(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        .count()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ApiToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiToolCall {
    pub id: String,
    pub r#type: String,
    pub function: ApiFunction,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiFunction {
    pub name: String,
    pub arguments: String,
}
#[derive(Clone)]
pub struct OpenAiCompatClient {
    config: Arc<parking_lot::Mutex<LlmConfig>>,
    client: reqwest::Client,
    gate: Arc<Semaphore>,
    model_management_supported: Arc<AtomicBool>,
}
impl OpenAiCompatClient {
    pub fn new(config: LlmConfig) -> Self {
        let client = {
            let mut builder = reqwest::Client::builder();
            if let Some(key) = config
                .api_key
                .as_ref()
                .map(|k| k.0.trim())
                .filter(|k| !k.is_empty())
            {
                let mut headers = reqwest::header::HeaderMap::new();
                let value = format!("Bearer {}", key);
                match reqwest::header::HeaderValue::from_str(&value) {
                    Ok(v) => {
                        headers.insert(reqwest::header::AUTHORIZATION, v);
                        builder = builder.default_headers(headers);
                    }
                    Err(_) => {
                        // Invalid header value; proceed without Authorization.
                    }
                }
            }
            builder.build().unwrap_or_else(|_| reqwest::Client::new())
        };
        // Initialise the runtime flag from the explicit provider type.
        // For LmStudio we start optimistic (true) and flip to false if the probe fails.
        // For Vllm/Hosted we start false so we never even attempt the LM Studio API probe.
        let mgmt_initial = config.provider.supports_model_management();
        Self {
            config: Arc::new(parking_lot::Mutex::new(config)),
            client,
            gate: Arc::new(Semaphore::new(1)),
            model_management_supported: Arc::new(AtomicBool::new(mgmt_initial)),
        }
    }
    fn mark_model_management_unsupported(&self) {
        self.model_management_supported
            .store(false, Ordering::Relaxed);
    }
    fn is_model_management_unsupported_status(status: reqwest::StatusCode) -> bool {
        status == reqwest::StatusCode::NOT_FOUND
            || status == reqwest::StatusCode::METHOD_NOT_ALLOWED
    }
    fn host_has_explicit_port(host: &str) -> bool {
        let host = host.trim();
        if host.is_empty() {
            return false;
        }
        // Bracketed IPv6: "[::1]:1234"
        if host.starts_with('[') {
            let Some(end) = host.find(']') else {
                return false;
            };
            let rest = &host[end + 1..];
            if let Some(rest) = rest.strip_prefix(':') {
                return !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
            }
            return false;
        }

        // Hostname/IP with port: "localhost:1234" / "127.0.0.1:1234"
        if let Some((_, port)) = host.rsplit_once(':') {
            return !port.is_empty() && port.chars().all(|c| c.is_ascii_digit());
        }
        false
    }
    pub fn base_url(&self) -> String {
        let cfg = self.config.lock();
        let host = cfg.host.trim().trim_end_matches('/').to_string();
        // Allow full URLs in config (e.g. "http://localhost:1234").
        if host.contains("://") {
            return host;
        }
        // Allow "localhost:1234" without scheme.
        if Self::host_has_explicit_port(&host) {
            return format!("http://{}", host);
        }
        format!("http://{}:{}", host, cfg.port)
    }
    pub fn set_model(&self, model: String) {
        self.config.lock().model = model;
    }
    pub fn get_model(&self) -> String {
        self.config.lock().model.clone()
    }

    pub fn set_host_port(&self, host: String, port: u16) {
        let mut cfg = self.config.lock();
        cfg.host = host;
        cfg.port = port;
    }

    pub fn set_temperature(&self, temperature: f32) {
        self.config.lock().temperature = temperature;
    }

    pub fn set_reasoning_mode(&self, enabled: bool) {
        self.config.lock().reasoning_mode = enabled;
    }

    pub fn set_provider(&self, provider: crate::config::LlmProviderType) {
        // Update the config and reset the runtime AtomicBool to match the new provider.
        let mgmt = provider.supports_model_management();
        self.config.lock().provider = provider;
        self.model_management_supported
            .store(mgmt, Ordering::Relaxed);
    }

    pub fn set_context_summarize(&self, enabled: bool) {
        self.config.lock().context_summarize = enabled;
    }

    pub fn get_config(&self) -> parking_lot::MutexGuard<'_, LlmConfig> {
        self.config.lock()
    }

    async fn acquire_gate(&self) -> OwnedSemaphorePermit {
        self.gate
            .clone()
            .acquire_owned()
            .await
            .expect("semaphore closed")
    }

    pub async fn list_models_full(&self) -> Result<Vec<Model>> {
        let _permit = self.acquire_gate().await;
        let provider = self.config.lock().provider.clone();

        if provider.supports_model_management() {
            // LM Studio: try the proprietary /api/v1/models endpoint first.
            // If it returns 404/405 or any 5xx (e.g. RunPod gateway error for unknown routes)
            // we treat the backend as non-LM-Studio and fall through to /v1/models.
            let url = format!("{}/api/v1/models", self.base_url());
            if let Ok(res) = self.client.get(&url).send().await {
                let status = res.status();
                let text = res.text().await.unwrap_or_default();
                if !status.is_success() {
                    // Mark unsupported regardless of whether it's 404/405 or 5xx — all of
                    // these mean the backend is not LM Studio.
                    self.mark_model_management_unsupported();
                    // Fall through to /v1/models below.
                } else if let Ok(list) = serde_json::from_str::<ModelList>(&text) {
                    if !list.models.is_empty() {
                        return Ok(list.models);
                    }
                    if !list.data.is_empty() {
                        return Ok(list.data);
                    }
                }
            }
            // Probe failed or returned empty — fall through to /v1/models.
        }
        // vLLM / Hosted / LM Studio fallback: use the standard OpenAI-compat endpoint.
        let url = format!("{}/v1/models", self.base_url());
        let res = self.client.get(url).send().await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("/v1/models failed: {} {}", status, text));
        }
        let list: ModelList = res.json().await?;
        Ok(list.data)
    }

    #[allow(dead_code)]
    pub async fn list_models(&self) -> Result<Vec<String>> {
        let models = self.list_models_full().await?;
        Ok(models.into_iter().map(|m| m.id).collect())
    }

    pub async fn load_model(&self, model_id: &str) -> Result<()> {
        let _permit = self.acquire_gate().await;
        let url = format!("{}/api/v1/models/load", self.base_url());
        let load_config = self.config.lock().apply_load_profile_for_model(model_id);
        let body = model_load_body(model_id, &load_config);
        let res = self.client.post(url).json(&body).send().await?;
        let status = res.status();
        if !status.is_success() {
            if Self::is_model_management_unsupported_status(status) {
                self.mark_model_management_unsupported();
                return Ok(());
            }
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio load failed for '{}': {} {}",
                model_id,
                status,
                text
            ));
        }
        Ok(())
    }

    /// Load a model with a specific context_length override.
    /// Uses the semaphore gate to avoid racing with chat streaming.
    pub async fn load_model_with_context(
        &self,
        model_id: &str,
        context_length: usize,
    ) -> Result<()> {
        let _permit = self.acquire_gate().await;
        let url = format!("{}/api/v1/models/load", self.base_url());
        let load_config = {
            let mut cfg = self.config.lock();
            let mut load_config = cfg.apply_load_profile_for_model(model_id);
            load_config.context_length = context_length;
            cfg.context_length = context_length;
            load_config
        };
        let body = model_load_body(model_id, &load_config);
        let res = self.client.post(&url).json(&body).send().await?;
        let status = res.status();
        if !status.is_success() {
            if Self::is_model_management_unsupported_status(status) {
                self.mark_model_management_unsupported();
                return Ok(());
            }
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio load_model_with_context failed (model='{}', ctx={}): {} {}",
                model_id,
                context_length,
                status,
                text
            ));
        }
        Ok(())
    }

    pub async fn unload_instance(&self, instance_id: &str) -> Result<()> {
        let _permit = self.acquire_gate().await;
        let url = format!("{}/api/v1/models/unload", self.base_url());
        let body = serde_json::json!({
            "instance_id": instance_id,
        });
        let res = self.client.post(&url).json(&body).send().await?;
        let status = res.status();
        if !status.is_success() {
            if Self::is_model_management_unsupported_status(status) {
                self.mark_model_management_unsupported();
                return Ok(());
            }
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio unload failed for instance '{}': {} {}",
                instance_id,
                status,
                text
            ));
        }
        Ok(())
    }

    pub async fn unload_model(&self, model_id: &str) -> Result<()> {
        // LM Studio unload expects instance_id. We resolve model_id -> loaded instance ids first.
        let models = self
            .list_models_full()
            .await
            .context("LM Studio unload_model: list_models_full failed")?;
        let instances: Vec<String> = models
            .into_iter()
            .find(|m| m.id == model_id)
            .map(|m| m.loaded_instances.into_iter().map(|i| i.id).collect())
            .unwrap_or_default();

        if !instances.is_empty() {
            for iid in instances {
                self.unload_instance(&iid).await?;
            }
            return Ok(());
        }

        // Fallback for older LM Studio variants that accept {"model": "..."}.
        let url = format!("{}/api/v1/models/unload", self.base_url());
        let body_legacy = serde_json::json!({ "model": model_id });
        let res = self.client.post(&url).json(&body_legacy).send().await?;
        let status = res.status();
        if !status.is_success() {
            if Self::is_model_management_unsupported_status(status) {
                self.mark_model_management_unsupported();
                return Ok(());
            }
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio unload failed for model '{}': {} {}",
                model_id,
                status,
                text
            ));
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub async fn chat_complete(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        self.chat_complete_with_gate(messages, tools, true, None)
            .await
    }

    pub async fn chat_complete_no_gate(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        self.chat_complete_with_gate(messages, tools, false, None)
            .await
    }

    async fn chat_complete_with_gate(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
        acquire_gate: bool,
        temperature_override: Option<f32>,
    ) -> Result<serde_json::Value> {
        let _permit = if acquire_gate {
            Some(self.acquire_gate().await)
        } else {
            None
        };
        let url = format!("{}/v1/chat/completions", self.base_url());
        let (model, temperature, stop) = {
            let cfg = self.config.lock();
            (
                cfg.model.clone(),
                temperature_override.unwrap_or(cfg.temperature),
                cfg.stop_sequences
                    .iter()
                    .map(|stop| stop.trim())
                    .filter(|stop| !stop.is_empty())
                    .map(ToOwned::to_owned)
                    .collect(),
            )
        };
        let request = ChatRequest {
            model,
            messages,
            stream: false,
            temperature,
            stop,
            tools,
        };
        let res = self.client.post(url).json(&request).send().await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio chat_complete failed (model='{}'): {} {}",
                self.get_model(),
                status,
                text
            ));
        }
        Ok(res.json().await?)
    }

    pub async fn chat_stream(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
    ) -> Result<reqwest::Response> {
        let url = format!("{}/v1/chat/completions", self.base_url());
        let (model, temperature, stop) = {
            let cfg = self.config.lock();
            (
                cfg.model.clone(),
                cfg.temperature,
                cfg.stop_sequences
                    .iter()
                    .map(|stop| stop.trim())
                    .filter(|stop| !stop.is_empty())
                    .map(ToOwned::to_owned)
                    .collect(),
            )
        };
        let request = ChatRequest {
            model,
            messages,
            stream: true,
            temperature,
            stop,
            tools,
        };
        let res = self.client.post(url).json(&request).send().await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio chat_stream failed (model='{}'): {} {}",
                self.get_model(),
                status,
                text
            ));
        }
        Ok(res)
    }

    pub async fn chat_stream_locked(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
    ) -> Result<(reqwest::Response, OwnedSemaphorePermit)> {
        let permit = self.acquire_gate().await;
        let res = self.chat_stream(messages, tools).await?;
        Ok((res, permit))
    }

    pub async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>> {
        let _permit = self.acquire_gate().await;
        let url = format!("{}/v1/embeddings", self.base_url());
        let request = EmbeddingsRequest {
            model: model.to_string(),
            input: input.to_string(),
        };
        let res = self.client.post(url).json(&request).send().await?;
        let status = res.status();
        if !status.is_success() {
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!(
                "LM Studio embeddings failed (model='{}'): {} {}",
                model,
                status,
                text
            ));
        }
        let body: EmbeddingsResponse = res.json().await?;
        let first = body
            .data
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("Embeddings response had no data"))?;
        Ok(first.embedding)
    }
}

#[cfg(test)]
#[path = "openai_compat_tests/mod.rs"]
mod tests;

#[async_trait]
impl LlmProvider for OpenAiCompatClient {
    fn supports_model_management(&self) -> bool {
        // Explicit config takes precedence: Vllm/Hosted always returns false.
        // For LmStudio we additionally check the runtime flag, which is flipped to false
        // if the /api/v1/models probe fails at startup (e.g. older LM Studio builds).
        self.config.lock().provider.supports_model_management()
            && self.model_management_supported.load(Ordering::Relaxed)
    }

    fn sampling_temperature(&self) -> Option<f32> {
        Some(self.config.lock().temperature)
    }

    fn set_sampling_temperature(&self, temperature: f32) {
        self.set_temperature(temperature);
    }

    async fn list_models(&self) -> Result<Vec<String>, DomainError> {
        self.list_models()
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn chat_complete_with_sampling(
        &self,
        messages: Vec<Message>,
        tools: Vec<Value>,
        temperature: f32,
    ) -> Result<Value, DomainError> {
        self.chat_complete_with_gate(messages, tools, true, Some(temperature))
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn list_model_inventory(
        &self,
    ) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError> {
        let models = OpenAiCompatClient::list_models_full(self)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;
        // For vLLM/Hosted backends, every model listed by /v1/models is actively served —
        // report loaded_instances=1 so the UI shows the model as ready instead of prompting
        // the user to load it.  For LM Studio the real loaded_instances count is used.
        let mgmt = self.supports_model_management();
        Ok(models
            .into_iter()
            .map(|m| crate::app_core::interfaces::LlmModelInfo {
                id: m.id,
                loaded_instances: if mgmt { m.loaded_instances.len() } else { 1 },
            })
            .collect())
    }

    async fn chat_complete(
        &self,
        messages: Vec<Message>,
        tools: Vec<Value>,
    ) -> Result<Value, DomainError> {
        self.chat_complete(messages, tools)
            .await
            .map_err(|e| DomainError::Retryable(e.to_string()))
    }

    async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError> {
        self.embeddings(model, input)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn load_model(
        &self,
        model_id: &str,
        context_length: Option<usize>,
    ) -> Result<(), DomainError> {
        if let Some(ctx) = context_length {
            self.load_model_with_context(model_id, ctx)
                .await
                .map_err(|e| DomainError::Fatal(e.to_string()))
        } else {
            self.load_model(model_id)
                .await
                .map_err(|e| DomainError::Fatal(e.to_string()))
        }
    }

    async fn unload_model(&self, model_id: &str) -> Result<(), DomainError> {
        self.unload_model(model_id)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))
    }

    async fn chat_complete_stream(
        &self,
        messages: Vec<Message>,
        tools: Vec<Value>,
        sender: tokio::sync::mpsc::Sender<crate::app_core::interfaces::StreamEvent>,
    ) -> Result<(), DomainError> {
        use crate::app_core::interfaces::StreamEvent;

        let response = self
            .chat_stream(messages, tools)
            .await
            .map_err(|e| DomainError::Fatal(e.to_string()))?;

        let mut stream = response.bytes_stream();
        let mut full_content = String::new();
        let mut reasoning_accum = String::new();
        let mut current_tool_calls: Vec<StreamToolCall> = Vec::new();
        let mut tool_call_index: Option<usize> = None;
        let mut line_buf = String::new();
        let mut control_sanitizer = ControlTokenSanitizer::default();

        use futures::StreamExt;
        while let Some(chunk_result) = stream.next().await {
            let bytes = match chunk_result {
                Ok(b) => b,
                Err(e) => {
                    let _ = sender.send(StreamEvent::Error(e.to_string())).await;
                    return Err(DomainError::Fatal(e.to_string()));
                }
            };

            line_buf.push_str(&String::from_utf8_lossy(&bytes));

            while let Some(nl) = line_buf.find('\n') {
                let line = line_buf[..nl].trim_end_matches('\r').to_string();
                line_buf = line_buf[nl + 1..].to_string();
                let line = line.trim();
                if line.is_empty() || line == "data: [DONE]" {
                    continue;
                }
                if let Some(data) = line.strip_prefix("data: ") {
                    if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
                        for choice in &chunk.choices {
                            if let Some(ref delta) = choice.delta {
                                if let Some(ref rc) = delta.reasoning_content {
                                    reasoning_accum.push_str(rc);
                                }
                                if let Some(ref content) = delta.content {
                                    // Sanitize lone surrogates that can crash JSON serialization
                                    let clean: String = content
                                        .chars()
                                        .map(|c| {
                                            if (0xD800..=0xDFFF).contains(&(c as u32)) {
                                                '\u{FFFD}'
                                            } else {
                                                c
                                            }
                                        })
                                        .collect();
                                    let clean = control_sanitizer.push(&clean);
                                    if !clean.is_empty() {
                                        full_content.push_str(&clean);
                                        let _ = sender.send(StreamEvent::Chunk(clean)).await;
                                    }
                                }
                                if let Some(ref tool_calls) = delta.tool_calls {
                                    for tc in tool_calls {
                                        let idx = tc.index;
                                        if tool_call_index.map_or(true, |prev| idx != prev) {
                                            current_tool_calls.push(tc.clone());
                                            tool_call_index = Some(idx);
                                        } else if let Some(last) = current_tool_calls.last_mut() {
                                            if let Some(ref name) = tc.function.name {
                                                if last.function.name.is_none() {
                                                    last.function.name = Some(name.clone());
                                                }
                                            }
                                            if let Some(ref args) = tc.function.arguments {
                                                last.function.arguments = Some(format!(
                                                    "{}{}",
                                                    last.function
                                                        .arguments
                                                        .as_deref()
                                                        .unwrap_or(""),
                                                    args
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                            if let Some(ref reason) = choice.finish_reason {
                                if reason == "tool_calls" && !current_tool_calls.is_empty() {
                                    let tool_calls: Vec<ApiToolCall> = current_tool_calls
                                        .iter()
                                        .filter_map(|tc| {
                                            Some(ApiToolCall {
                                                id: tc.id.clone().unwrap_or_default(),
                                                r#type: tc
                                                    .r#type
                                                    .clone()
                                                    .unwrap_or_else(|| "function".to_string()),
                                                function: ApiFunction {
                                                    name: tc
                                                        .function
                                                        .name
                                                        .clone()
                                                        .unwrap_or_default(),
                                                    arguments: tc
                                                        .function
                                                        .arguments
                                                        .clone()
                                                        .unwrap_or_default(),
                                                },
                                            })
                                        })
                                        .collect();
                                    let resp = serde_json::json!({
                                        "choices": [{
                                            "message": {
                                                "role": "assistant",
                                                "content": null,
                                                "tool_calls": tool_calls,
                                            },
                                            "finish_reason": "tool_calls",
                                        }]
                                    });
                                    full_content.clear();
                                    let _ = sender
                                        .send(StreamEvent::Stop(
                                            Some(serde_json::to_string(&resp).unwrap_or_default()),
                                            reason.clone(),
                                        ))
                                        .await;
                                    return Ok(());
                                } else {
                                    let tail = control_sanitizer.finish();
                                    if !tail.is_empty() {
                                        full_content.push_str(&tail);
                                        let _ = sender.send(StreamEvent::Chunk(tail)).await;
                                    }
                                    let final_content = if full_content.is_empty() {
                                        // Model produced no visible content. If there were
                                        // reasoning tokens, wrap them so finalize_assistant_text
                                        // can surface an excerpt instead of a bare retry note.
                                        if !reasoning_accum.is_empty() {
                                            Some(format!("<think>{}</think>", reasoning_accum))
                                        } else {
                                            None
                                        }
                                    } else {
                                        Some(full_content.clone())
                                    };
                                    let _ = sender
                                        .send(StreamEvent::Stop(final_content, reason.clone()))
                                        .await;
                                    return Ok(());
                                }
                            }
                        }
                    }
                }
            }
        }

        let tail = control_sanitizer.finish();
        if !tail.is_empty() {
            full_content.push_str(&tail);
            let _ = sender.send(StreamEvent::Chunk(tail)).await;
        }
        let _ = sender.send(StreamEvent::Done(Some(full_content))).await;
        Ok(())
    }
}
