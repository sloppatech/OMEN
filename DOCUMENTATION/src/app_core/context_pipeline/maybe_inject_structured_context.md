## maybe_inject_structured_context

**Syntax:**
```rs
pub async fn maybe_inject_structured_context(
    session: &std::sync::Arc<tokio::sync::Mutex<Session>>,
    session_id: &str,
    query: &str,
    security: &SecurityConfig,
    config: &Config,
) -> Option<BuiltStructuredContext>
```

**Description:**
Constructs a structured context for the given query, updates the current session with the generated prompt, and persists SCP metadata to the configured storage.

**Parameters:**
- `session` — Shared mutable reference to the active session state managed by Tokio mutex.
- `session_id` — Unique string identifier for the current user session.
- `query` — Input text used as the basis for generating the structured context plan.
- `security` — Security configuration object enforcing rules during context building.
- `config` — Application configuration containing output paths and database settings.

**Returns:**
The constructed `BuiltStructuredContext` on success; returns `None` if context generation fails or persists nothing.

**Example:**
```rs
let result = maybe_inject_structured_context(
    session, 
    "session_123", 
    user_query, 
    &security_config, 
    &app_config
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [persist_session_last_scp](persist_session_last_scp.md)
- [build_structured_context_for_query](build_structured_context_for_query.md)
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
<!-- OMEN:SEE_ALSO:END -->
