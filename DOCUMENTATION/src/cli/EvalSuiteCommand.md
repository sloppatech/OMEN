## EvalSuiteCommand

**Syntax:**
```rs
pub enum EvalSuiteCommand {
    Run {
        suite_id: String,
        strict: bool,
        analyze: bool,
        notes: Option<String>,
    },
    Search {
        suite_id: String,
        variants_file: std::path::PathBuf,
        max_trials: usize,
        concurrency: usize,
        target_score: f64,
    },
}
```

**Description:**
Enumerates the CLI commands for evaluating test suites, supporting direct execution and bounded variant search.

**Parameters:**
- `Run` — Executes a test suite by ID.
  - `suite_id` — Identifier of the target suite.
  - `strict` — Enables strict evaluation mode (`false` by default).
  - `analyze` — Enables detailed analysis during execution (`false` by default).
  - `notes` — Optional custom notes to attach to the run.
- `Search` — Runs a bounded variant search against a specified suite.
  - `suite_id` — Identifier of the target suite.
  - `variants_file` — Path to the file containing candidate variants.
  - `max_trials` — Maximum number of search iterations (`8` by default).
  - `concurrency` — Number of parallel search threads (`1` by default).
  - `target_score` — Minimum score threshold to terminate the search (`1.0` by default).

**Example:**
```rs
let cmd = EvalSuiteCommand::Search {
    suite_id: "suite_42".to_string(),
    variants_file: PathBuf::from("candidates.json"),
    max_trials: 16,
    concurrency: 4,
    target_score: 0.95,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cli](Cli.md)
- [Command](Command.md)
- [DocsCommand](DocsCommand.md)
- [EvalCommand](EvalCommand.md)
- [run_cli_if_requested](run_cli_if_requested.md)
<!-- OMEN:SEE_ALSO:END -->
