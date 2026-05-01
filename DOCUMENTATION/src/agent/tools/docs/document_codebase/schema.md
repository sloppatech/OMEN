## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON schema object defining the configuration parameters for the Rust codebase documentation tool. It specifies properties such as output paths, AST parsing limits, and LLM interaction settings.

**Parameters:**
- `path` — Root directory to document (string). Defaults to '.'.
- `representation` — Representation format for Rust files: `code`, `ast_nit`, or `hybrid`. Defaults to `code`.
- `ast_max_nodes` — Maximum AST nodes before truncation when using `ast_nit`. Defaults to 50,000.
- `ast_max_output_chars` — Maximum output characters for AST representation. Defaults to 200,000.
- `ast_max_leaf_text_len` — Maximum length for captured identifiers or literals in the AST. Defaults to 80.
- `see_also` — Delphi-style crosslink mode: `none`, `auto`, `curated`, or `both`. Defaults to `both`.
- `see_also_max` — Maximum number of "See also" links generated (integer). Default is 8.
- `curation_path` — Path to an optional YAML file for curated crosslinks. Defaults to `{doc_root}/.curation.yaml`.
- `curation_mode` — Default merge strategy for curated links: `replace` or `append`. Defaults to `replace`.
- `refresh_links` — If true, refresh existing "See also" blocks without invoking the LLM (boolean). Defaults to false.
- `doc_root` — Output directory root for documentation files. Defaults to `./DOCUMENTATION`.
- `extensions` — List of file extensions (without dots) to include in processing (array of strings). Defaults to `["rs", "c", "h", "ino"]`.
- `force` — If true, ignores saved state and restarts the documentation process from scratch (boolean). Defaults to false.
- `max_parallel` — Maximum number of concurrent LLM calls allowed (integer). Defaults to 3.

**Returns:**
A JSON value representing the schema with `type`, `properties`, and `required` fields for validation purposes.

**Example:**
```rs
let config_schema = agent.schema();
// Returns a JSON object describing all available configuration options
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [CuratedRef](CuratedRef.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
