## Command

**Syntax:**
```rs
pub enum Command {
    Docs { command: DocsCommand },
    Eval { command: EvalCommand },
}
```

**Description:**
Represents the top-level CLI commands supported by the application, delegating to specific sub-commands for documentation or evaluation tasks.

**Parameters:**
None (This is an enumeration type).

**Example:**
```rs
// Usage via clap derived from this enum structure:
// cli docs --help   // Invokes DocsCommand
// cli eval --code   // Invokes EvalCommand
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsCommand](DocsCommand.md)
- [EvalCommand](EvalCommand.md)
- [Cli](Cli.md)
- [run_cli_if_requested](run_cli_if_requested.md)
<!-- OMEN:SEE_ALSO:END -->
