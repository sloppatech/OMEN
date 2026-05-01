## Cli

**Syntax:**
```rs
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}
```

**Description:**
Represents the root command-line interface structure that holds an optional subcommand. It serves as the entry point for parsing arguments using the `clap` crate.

**Parameters:**
- `command` — An optional instance of the `Command` enum, representing the specific action or subcommand provided by the user.

**Returns:**
N/A (Struct definition).

**Example:**
```rs
// Initialize with a default command
let cli = Cli {
    command: Some(Command::Run),
};

// Initialize without any subcommand specified yet
let empty_cli = Cli {
    command: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Command](Command.md)
- [DocsCommand](DocsCommand.md)
- [EvalCommand](EvalCommand.md)
- [run_cli_if_requested](run_cli_if_requested.md)
<!-- OMEN:SEE_ALSO:END -->
