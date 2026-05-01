## generate_module_summaries

**Syntax:**
```rs
async fn generate_module_summaries(
    root: &Path,
    doc_root: &Path,
    file_symbols: &(PathBuf, Vec<Tag>),
    worker_client: &OpenAiCompatClient,
    primary_client: Option<&OpenAiCompatClient>,
    is_worker_remote: bool,
    module_summary_force: bool,
    module_summaries_recursive: bool,
) -> ModuleSummaryGenerationReport;
```

**Description:**
Generates markdown summaries for individual modules and optionally a crate-level summary by invoking LLM APIs. Respects state files to skip already-generated content unless forced.

**Parameters:**
- `root` — The source code root directory path containing modules to summarize
- `doc_root` — The output documentation directory where summaries will be written
- `file_symbols` — Collection of file paths and their associated symbol information (tags) for analysis
- `worker_client` — LLM client used to generate module narrative content
- `primary_client` — Optional secondary LLM client for fallback or parallel operations
- `is_worker_remote` — Flag indicating if the worker client is running on a remote system
- `module_summary_force` — When true, forces regeneration of all summaries regardless of state files
- `module_summaries_recursive` — When false, only generates module summaries; when true, also generates crate summary

**Returns:**
ModuleSummaryGenerationReport containing statistics: generated_modules count, skipped_modules count, errors count, and flags for skipped/generated crate summary.

**Example:**
```rs
// Basic usage with force generation enabled
let report = generate_module_summaries(
    &source_root,
    &doc_root,
    &file_symbols,
    &worker_client,
    None,  // no primary client
    false, // local worker
    true,  // force regeneration
    true,  // include crate summary
).await;

println!("Generated {} modules, errors: {}", report.generated_modules, report.errors);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModuleSummaryGenerationReport](ModuleSummaryGenerationReport.md)
- [default_module_purpose](default_module_purpose.md)
- [default_module_architecture](default_module_architecture.md)
- [default_module_entry_points](default_module_entry_points.md)
- [parse_module_narrative](parse_module_narrative.md)
- [render_module_summary_markdown](render_module_summary_markdown.md)
- [module_summary_state_matches](module_summary_state_matches.md)
- [write_summary_state](write_summary_state.md)
<!-- OMEN:SEE_ALSO:END -->
