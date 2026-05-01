## session_set_llm_kv_cache_offload

**Syntax:**
```rs
pub async fn session_set_llm_kv_cache_offload(&self, enabled: bool) -> Result<(), DomainError>
```

**Description:**
Enables or disables the offloading of LLM key-value cache to improve memory management during inference. This function updates the client configuration within the active session context.

**Parameters:**
- `enabled` — A boolean flag indicating whether KV cache offload should be enabled (`true`) or disabled (`false`).

**Returns:**
Returns an empty result on success, or a `DomainError` if the session cannot be accessed or locked.

**Example:**
```rs
// Enable KV cache offloading
session_set_llm_kv_cache_offload(true).await?;

// Disable KV cache offloading
session_set_llm_kv_cache_offload(false).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
