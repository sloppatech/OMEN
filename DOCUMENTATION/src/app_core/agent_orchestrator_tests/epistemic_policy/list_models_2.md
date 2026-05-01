## list_models

**Syntax:**
```rs
async fn list_models(&self) -> Result<Vec<String>, DomainError>
```

**Description:**
Asynchronously retrieves a list of identifiers for all available models managed by the orchestrator. It returns an empty vector if no models are currently configured.

**Parameters:**
- `&self` — A reference to the agent orchestrator instance containing the model list logic.

**Returns:**
A `Result` containing a vector of strings (`Vec<String>`) representing the names of all available models, or a `DomainError` if listing fails.

**Example:**
```rs
let models = self.list_models().await?;
println!("Available models: {:?}", models);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [list_models](list_models.md)
- [new](new_2.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
