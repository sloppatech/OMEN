[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## ContextPipelineConfig

**Syntax:**
```rs
pub struct ContextPipelineConfig {
    pub enabled: bool,
    pub auto_build: bool,
    pub inject_on_resume: bool,
    pub max_files: usize,
    pub representation: String,
    pub output_dir: String,
    pub inject_explain: bool,
    pub include_repo_map: bool,
    pub repo_map_mode: String,
    pub include_memory_semantic: bool,
    pub include_docs_semantic: bool,
    pub semantic_max_results: usize,
    pub supplement_max_chars: usize,
    pub max_total_tokens_est: usize,
    pub max_file_chars: usize,
    pub auto_tune_max_file_chars: bool,
    pub use_line_ranges: bool,
    pub range_context_lines: usize,
    pub range_merge_gap_lines: usize,
    pub max_ranges_per_file: usize,
    pub include_file_header_lines: usize,
    pub include_impact_analysis: bool,
    pub impact_max_depth: usize,
    pub impact_max_nodes: usize,
    pub include_codebase_bm25: bool,
    pub bm25_max_results: usize,
}
```

**Description:**
Defines the configuration parameters for the OMEN Context Pipeline, controlling how Structured Context Packages (SCPs) are built, persisted, and injected into system prompts. It governs file selection strategies, semantic supplements, impact analysis, and token budgeting constraints.

**Parameters:**
- `enabled` — If true, enables automatic SCP generation per user turn by querying GraphStore.
- `auto_build` — If true, persists the built SCP to disk and injects it into the system context automatically.
- `inject_on_resume` — If true, re-injects a previously persisted SCP when a session is resumed, even if auto-building is disabled.
- `max_files` — Hard limit on the number of files included in an SCP plan or build operation.
- `representation` — Specifies the code representation format: "code", "ast_nit" (Rust only), or "hybrid".
- `output_dir` — Filesystem path where generated SCP JSON artifacts are stored.
- `inject_explain` — If true, appends a deterministic summary explaining why specific files were included in the payload.
- `include_repo_map` — If true, includes a repo map supplement (lite or focus mode) within the SCP payload.
- `repo_map_mode` — Controls repo map detail level: "lite" for speed or "focus" for detailed Postgres-specific analysis.
- `include_memory_semantic` — If true, supplements the context with semantic memory hits from the vector database.
- `include_docs_semantic` — If true, supplements the context with semantic documentation hits from the vector database.
- `semantic_max_results` — Maximum number of results returned for semantic memory or document supplement queries.
- `supplement_max_chars` — Hard character cap per supplement block to ensure prompt size remains bounded.
- `max_total_tokens_est` — Heuristic budget (in tokens) for SCP file bodies, used to derive per-file character limits.
- `max_file_chars` — Absolute maximum characters allowed per individual file within an SCP build.
- `auto_tune_max_file_chars` — If true, dynamically calculates per-file char limits based on the total token estimate and file count.
- `use_line_ranges` — If true, passes specific line ranges to the builder instead of truncating whole files.
- `range_context_lines` — Number of context lines included around each requested code range.
- `range_merge_gap_lines` — Merges adjacent line ranges if the gap between them is within this threshold.
- `max_ranges_per_file` — Maximum number of distinct line ranges passed to the builder for a single file.
- `include_file_header_lines` — If >0, always includes the first N lines as a header range per file when using line ranges.
- `include_impact_analysis` — If true, includes a deterministic impact analysis supplement for edit or patch queries.
- `impact_max_depth` — Maximum BFS traversal depth for impact analysis calculations.
- `impact_max_nodes` — Hard cap on the number of nodes considered during impact analysis.
- `include_codebase_bm25` — If true (and using Postgres), uses BM25 text search to identify file candidates; ignored on SQLite.
- `bm25_max_results` — Maximum results returned by the BM25 codebase search engine.

**Returns:**
N/A (Configuration struct).

**Example:**
```rs
let config = ContextPipelineConfig {
    enabled: true,
    auto_build: false,
    output_dir: "./scp_cache".to_string(),
    max_files: 10,
    representation: "hybrid".to_string(),
    include_repo_map: true,
    repo_map_mode: "focus".to_string(),
    max_total_tokens_est: 8000,
    max_file_chars: 20000,
    use_line_ranges: true,
    range_context_lines: 5,
    include_impact_analysis: true,
    impact_max_depth: 3,
    bm25_max_results: 15,
    ..Default::default() // Use defaults for unspecified fields
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
