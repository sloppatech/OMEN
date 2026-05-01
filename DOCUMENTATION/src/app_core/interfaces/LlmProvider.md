## LlmProvider

**Syntax:**
```rs
pub trait LlmProvider: Send + Sync + std::any::Any {
    async fn list_models(&self) -> Result<Vec<String>, DomainError>;
    async fn list_model_inventory(&self) -> Result<Vec<LlmModelInfo>, DomainError>;
    async fn chat_complete(&self, messages: Vec<Message>, tools: Vec<Value>) -> Result<Value, DomainError>;
    async fn chat_complete_stream(
        &self,
        messages: Vec<Message>,
        tools: Vec<Value>,
        sender: mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError>;
    async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>;
    async fn load_model(&self, model_id: &str, context_length: Option<usize>) -> Result<(), DomainError>;
    async fn unload_model(&self, model_id: &str) -> Result<(), DomainError>;
}
```

**Description:**
Defines the standard interface for interacting with Large Language Model providers. It ensures thread safety via `Send` and `Sync` bounds while enabling dynamic type inspection through `Any`.

**Parameters:**
- `list_models` — Returns a vector of available model IDs supported by the provider.
- `list_model_inventory` — Returns detailed metadata (`LlmModelInfo`) for each available model.
- `chat_complete` — Performs synchronous chat completion using provided messages and optional tools; returns raw JSON response.
- `chat_complete_stream` — Initiates a streaming chat session, pushing events to the provided channel instead of returning immediately.
- `embeddings` — Generates embedding vectors (`Vec<f32>`) for a given input string using a specific model.
- `load_model` — Loads a specified model into memory with an optional context length constraint.
- `unload_model` — Unloads a previously loaded model from memory to free resources.

**Returns:**
- `list_models`, `list_model_inventory`, `chat_complete`, `embeddings` — Returns the respective data structures or results wrapped in a `Result`.
- `load_model`, `unload_model`, `chat_complete_stream` — Returns `()` (unit type) upon success to indicate completion status.

**Example:**
```rs
// Initialize provider and list available models
let provider: Box<dyn LlmProvider> = get_provider();
match provider.list_models().await {
    Ok(models) => println!("Available models: {:?}", models),
    Err(e) => eprintln!("Failed to list models: {}", e),
}

// Stream a chat response
use tokio::sync::mpsc;
let (tx, mut rx) = mpsc::channel(32);
provider.chat_complete_stream(messages, tools, tx).await?;
while let Some(event) = rx.recv().await {
    // Handle streaming event
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [fmt](fmt.md)
- [from](from.md)
- [StorageRepo](StorageRepo.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
