## build_structured_context_for_query

**Syntax:**
```rs
pub async fn build_structured_context_for_query(
    query: &str,
    security: &SecurityConfig,
    config: &Config,
) -> anyhow::Result<Option<BuiltStructuredContext>>
```

**Description:**
Constructs a `BuiltStructuredContext` by orchestrating file retrieval, semantic search, and impact analysis based on the input query and configuration. It dynamically composes structured context supplements (e.g., repo maps, memory searches) and executes a build tool to generate a final prompt optimized for LLM consumption.

**Parameters:**
- `query` — The user's natural language request used for file planning and semantic search queries.
- `security` — Security configuration object required to authorize tool execution and validate inputs.
- `config` — Global application configuration containing settings for the context pipeline (e.g., enabled flags, limits, storage backend).

**Returns:**
An `Ok(Some(BuiltStructuredContext))` containing the generated prompt hash, file list, representation details, and plan items if successful; `Ok(None)` if the pipeline is disabled or no relevant files are found.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
<!-- OMEN:SEE_ALSO:END -->
