## DocProgressState

**Syntax:**
```rs
pub struct DocProgressState {
    pub total_files: usize,
    pub completed_files: usize,
    pub current_file: String,
    pub current_symbol: String,
    pub total_symbols: usize,
    pub completed_symbols: usize,
    pub elapsed_ms: u64,
    pub status: String,
    pub file_timings: Vec<(String, u64)>,
}
```

**Description:**
Represents the current state of a documentation generation process, tracking progress metrics for files and symbols. It includes timing data and a log of individual file processing durations.

**Fields:**
- `total_files` — Total number of source files to be processed.
- `completed_files` — Number of source files successfully processed so far.
- `current_file` — The name of the source file currently being processed.
- `current_symbol` — The name of the specific symbol currently being documented within the active file.
- `total_symbols` — Total number of symbols found across all target files.
- `completed_symbols` — Number of symbols that have been fully documented.
- `elapsed_ms` — Total time elapsed since the start of the process, measured in milliseconds.
- `status` — A human-readable string describing the current stage or state of operation (e.g., "Scanning", "Writing").
- `file_timings` — A list of tuples containing the filename and the time taken to process that specific file, used for performance analysis.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
