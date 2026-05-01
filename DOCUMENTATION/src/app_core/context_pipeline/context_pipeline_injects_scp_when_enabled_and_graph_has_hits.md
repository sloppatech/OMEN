## context_pipeline_injects_scp_when_enabled_and_graph_has_hits

**Syntax:**
```rs
async fn context_pipeline_injects_scp_when_enabled_and_graph_has_hits()
```

**Description:**
Integration test verifying that when the context pipeline is enabled and graph symbols are present, the generated structured prompt includes SCP markers and impact analysis text.

**Example:**
```rs
// Ensure pipeline config enables SCP injection
cfg.context_pipeline.enabled = true;
cfg.context_pipeline.auto_build = true;
// Result: built.prompt contains "<scp>" and "[SCP]"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_structured_context_for_query](build_structured_context_for_query.md)
- [permissive_security](permissive_security.md)
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
<!-- OMEN:SEE_ALSO:END -->
