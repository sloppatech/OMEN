## list_model_inventory

**Syntax:**
```rs
async fn list_model_inventory(&self) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError>
```

**Description:**
Asynchronously retrieves a complete inventory listing of all available large language models (LLMs). This function is used to query the system's registered model catalog.

**Parameters:**
- `&self` — A reference to the agent orchestrator instance containing the inventory logic.

**Returns:**
A `Result` containing either a vector (`Vec`) of `LlmModelInfo` structures (on success) or a `DomainError` (on failure).

**Example:**
```rs
let inventory = self.list_model_inventory().await;
match inventory {
    Ok(models) => println!("Found {} models.", models.len()),
    Err(e) => eprintln!("Failed to list model inventory: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [list_model_inventory](list_model_inventory.md)
- [new](new_2.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
