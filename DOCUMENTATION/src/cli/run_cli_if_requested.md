## run_cli_if_requested

**Syntax:**
```rs
pub async fn run_cli_if_requested(config: &Config) -> Result<bool>
```

**Description:**
Parses command-line arguments and executes the requested subcommand (Docs ingestion or Eval execution). Returns `true` if a valid command was identified and executed, or `false` if no command was provided.

**Parameters:**
- `config` — A reference to the global `Config` struct used for configuration context during operations.

**Returns:**
A boolean indicating whether a command was processed (`true`) or skipped because no CLI arguments were provided (`false`).

**Example:**
```rs
// Execute docs ingestion if requested via CLI
let success = run_cli_if_requested(&config).await?;
if !success {
    // Proceed with default application logic
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cli](Cli.md)
- [Command](Command.md)
- [DocsCommand](DocsCommand.md)
- [EvalCommand](EvalCommand.md)
<!-- OMEN:SEE_ALSO:END -->
