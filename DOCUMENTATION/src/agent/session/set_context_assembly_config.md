## set_context_assembly_config

**Syntax:**
```rs
set_context_assembly_config(config: ContextAssemblyConfig)
```

**Description:**
Initializes or updates the internal context assembly state using the provided configuration object. This function resets artifact tracking counts and sets the maximum number of artifacts that can be seen during processing.

**Parameters:**
- `config` — The required configuration structure containing settings for context assembly, including limits on visible artifacts.

**Example:**
```rs
let new_config = ContextAssemblyConfig { max_seen_artifacts: 100, /* other fields */ };
self.set_context_assembly_config(new_config);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [Session](Session.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_retrieval_context_prompt](set_retrieval_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
