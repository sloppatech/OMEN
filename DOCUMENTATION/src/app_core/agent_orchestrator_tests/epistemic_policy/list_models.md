## list_models

**Syntax:**
```rs
async fn list_models(&self) -> Result<Vec<String>, DomainError>
```

**Description:**
Retrieves a list of all available models configured for the orchestrator. Returns an empty vector if no models are found or initialized.

**Returns:**
A `Result` containing a vector of strings, where each string is the identifier of an available model.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
