## chat_complete_stream

**Syntax:**
```rs
async fn chat_complete_stream(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>,
    ) -> Result<(), DomainError>
```

**Description:**
Processes the final stage of a chat interaction by executing the stored response plan, sending the appropriate stop or tool call signal downstream.

**Parameters:**
- `messages` — The conversation history used to determine context and routing decisions.
- `tools` — A list of available tools defined by their JSON schemas.
- `sender` — The asynchronous sender used to transmit the final stream event (e.g., stop or tool call).

**Returns:**
A `Result<(), DomainError>` indicating success if the streaming process was initiated correctly, or a domain error otherwise.

**Example:**
```rs
// Assuming 'self' is initialized and holds response plans:
let messages = vec![/* ... */];
let tools = vec![/* ... */];
let sender = mpsc::channel(1).0;

chat_complete_stream(&self, messages, tools, sender).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [tool_names_from_schemas](tool_names_from_schemas.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
<!-- OMEN:SEE_ALSO:END -->
