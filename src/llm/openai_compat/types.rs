use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StreamToolCall {
    pub id: Option<String>,
    #[serde(default)]
    pub index: usize,
    #[allow(dead_code)]
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    #[serde(default)]
    pub function: StreamFunction,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StreamFunction {
    pub name: Option<String>,
    pub arguments: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StreamDelta {
    pub content: Option<String>,
    // Qwen3.x / DeepSeek-R1 variants stream thinking tokens in a separate field.
    pub reasoning_content: Option<String>,
    #[serde(default)]
    pub tool_calls: Option<Vec<StreamToolCall>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StreamChoice {
    #[serde(default)]
    pub delta: Option<StreamDelta>,
    // Some LM Studio / llama.cpp versions emit `stop_reason` instead of `finish_reason`.
    #[serde(alias = "stop_reason")]
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct StreamChunk {
    #[serde(default)]
    pub choices: Vec<StreamChoice>,
}

#[derive(Debug, Serialize)]
pub(super) struct ChatRequest {
    pub(super) model: String,
    pub(super) messages: Vec<super::Message>,
    pub(super) stream: bool,
    pub(super) temperature: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) stop: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) tools: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub(super) struct EmbeddingsRequest {
    pub(super) model: String,
    pub(super) input: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct EmbeddingsResponse {
    pub(super) data: Vec<EmbeddingData>,
}

#[derive(Debug, Deserialize)]
pub(super) struct EmbeddingData {
    pub(super) embedding: Vec<f32>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoadedInstance {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct Model {
    #[serde(alias = "key")]
    pub id: String,
    #[allow(dead_code)]
    pub state: Option<String>,
    #[serde(default)]
    pub loaded_instances: Vec<LoadedInstance>,
}

#[derive(Debug, Deserialize)]
pub(super) struct ModelList {
    #[serde(default)]
    pub(super) data: Vec<Model>,
    #[serde(default)]
    pub(super) models: Vec<Model>,
}
