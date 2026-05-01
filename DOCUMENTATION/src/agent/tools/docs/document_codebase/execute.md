## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Asynchronously generates Delphi 5-style Markdown documentation for symbols (functions, structs, enums, traits) found within a codebase. It utilizes an LLM to analyze symbol snippets, supports parallel processing with configurable limits, and automatically constructs cross-file "See also" links based on curated or auto-detected dependencies.

**Parameters:**
- `args` — A JSON object containing execution parameters such as:
  - `path`: Root directory to scan (default ".")
  - `doc_root`: Output directory for documentation (default "./DOCUMENTATION")
  - `extensions`: List of file extensions to process (default "rs", "c", "h", "ino")
  - `ast_max_nodes`, `ast_max_output_chars`, `ast_max_leaf_text_len`: Limits for AST analysis.
  - `see_also_mode`: Mode for generating cross-references (`None`, `Auto`, `Curated`, `Both`).
  - `curation_mode`: How to handle curated symbol overrides (`replace` or `append`).
  - `force`: Force re-generation of existing documentation.
  - `max_parallel`: Maximum concurrent worker tasks.
- `security` — A security configuration object used to validate file paths against traversal attacks.
- `config` — The application configuration containing LLM settings (host, port) and event bus references.

**Returns:**
A formatted string summary of the operation including files scanned, symbols found, count of documented/skipped/error cases, output path, and total execution time in seconds.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
