## commit_edit

**Syntax:**
```rs
pub(crate) async fn commit_edit(&mut self, field: ConfigFieldId)
```

**Description:**
Applies the current value from the editor buffer to the specified configuration field, validates numeric inputs where required, and triggers necessary system updates or event notifications. This function handles LLM settings, storage paths, UI themes, security rules, vector database parameters, and auxiliary host configurations.

**Parameters:**
- `field` — A `ConfigFieldId` enum variant identifying which specific configuration parameter (e.g., LlmModel, StorageSqlitePath) is being updated.

**Example:**
```rs
// Simulating a user changing the LLM model in the UI
let field = ConfigFieldId::LlmModel;
self.commit_edit(field).await;
// Result: self.config.llm.model is updated and session_set_llm_model is called via the command bus.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [recompute_restart_required](recompute_restart_required.md)
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
<!-- OMEN:SEE_ALSO:END -->
