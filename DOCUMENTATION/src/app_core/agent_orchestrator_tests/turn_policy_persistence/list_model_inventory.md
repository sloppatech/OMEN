## list_model_inventory

**Syntax:**
```rs
async fn list_model_inventory(&self) -> Result<Vec<crate::app_core::interfaces::LlmModelInfo>, DomainError>
```

**Description:**
Asynchronously retrieves a comprehensive inventory of all available Language Model (LLM) metadata configured for the system.

**Parameters:**
- `&self` — A reference to the current orchestrator instance, necessary for accessing internal state or configuration.

**Returns:**
A `Result` containing a vector (`Vec`) of `LlmModelInfo`, detailing each available model and its associated properties.

**Example:**
```rs
// Assuming 'orchestrator' is an initialized instance
match orchestrator.list_model_inventory().await {
    Ok(models) => println!("Found {} models.", models.len()),
    Err(e) => eprintln!("Error listing inventory: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
