## DocsCommand

**Syntax:**
```rs
pub enum DocsCommand {
    IngestDirectory {
        root: PathBuf,
        krate: String,
        scope: String,
        format: String,
        embed: bool,
        max_files: Option<usize>,
    },
}
```

**Description:**
Represents the subcommand for ingesting documentation directories or files into the OMEN docs database, with optional integration to Qdrant. It supports flexible configuration of scope, input format, and ingestion limits.

**Parameters:**
- `root` — Path to a directory (ingested recursively) or a single file containing documentation sources.
- `krate` — The crate label or namespace under which the documentation will be stored (e.g., 'fpc' or 'lazarus').
- `scope` — Target scope for the ingestion, either `'global'` or `'project'`; defaults to `'global'`.
- `format` — Expected input format of the source files: `'auto'`, `'html'`, `'markdown'`, or `'text'`; defaults to `'auto'`.
- `embed` — If set to true, additionally embeds the content into the Qdrant docs collection.
- `max_files` — An optional integer cap on the number of files ingested, primarily useful for testing purposes.

**Returns:**
This is an enum variant used within a command-line parser and does not return a value directly.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Cli](Cli.md)
- [Command](Command.md)
- [EvalCommand](EvalCommand.md)
- [run_cli_if_requested](run_cli_if_requested.md)
<!-- OMEN:SEE_ALSO:END -->
