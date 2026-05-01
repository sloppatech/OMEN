## set_llm_model

**Syntax:**
```rs
pub fn set_llm_model(&self, model: String)
```

**Description:**
Sets the active LLM model by downcasting the internal provider to an `OpenAiCompatClient` and invoking its configuration method. This operation is conditional, executing only if the current provider instance matches the expected client type.

**Parameters:**
- `model` — The name or identifier of the LLM model to configure on the LmStudio client.

**Example:**
```rs
// Assuming 'bus' is an instance of the type containing this method:
bus.set_llm_model("llama-2".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_session_async](set_session_async.md)
<!-- OMEN:SEE_ALSO:END -->
