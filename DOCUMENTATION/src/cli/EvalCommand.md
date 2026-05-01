## EvalCommand

**Syntax:**
```rs
pub enum EvalCommand {
    List,
    Run {
        eval_id: String,
        strict: bool,
        analyze: bool,
    },
}
```

**Description:**
Represents the available commands for managing and executing evaluation scripts. It supports listing available IDs or running a specific evaluation with optional configuration flags.

**Parameters:**
- `List` — Command to list all available eval identifiers.
- `Run { eval_id, strict, analyze }` — Command to execute a specific evaluation.
  - `eval_id` — The unique identifier of the evaluation to run (e.g., `EXP_001_menu_toggle`).
  - `strict` — If true, forces the process to exit with a non-zero status code on failure, suitable for CI or release gating.
  - `analyze` — If true, generates an additional `analysis.json` artifact alongside standard output.

**Example:**
```rs
// Run evaluation "EXP_001" strictly and generate analysis artifacts
let cmd = EvalCommand::Run {
    eval_id: String::from("EXP_001_menu_toggle"),
    strict: true,
    analyze: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cli](Cli.md)
- [Command](Command.md)
- [DocsCommand](DocsCommand.md)
- [run_cli_if_requested](run_cli_if_requested.md)
<!-- OMEN:SEE_ALSO:END -->
