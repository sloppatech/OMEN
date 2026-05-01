## list\_model\_inventory

**Syntax:**
```rs
async fn list_model_inventory(&self) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError>
```

**Description:**
Retrieves a list of all available LLM models known to the system. It returns an empty vector upon successful execution in this implementation.

**Parameters:**
- `&self` — Reference to the orchestrator instance containing the inventory logic.

**Returns:**
A `Result` containing a vector (`Vec`) of `LlmModelInfo`, which details each available language model, or a `DomainError` if retrieval fails.

**Example:**
```rs
let inventory = self.list_model_inventory().await?;
if !inventory.is_empty() {
    println!("Found {} models.", inventory.len());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
