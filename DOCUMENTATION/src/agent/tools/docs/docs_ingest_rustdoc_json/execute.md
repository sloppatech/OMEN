## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Ingests documentation items from a `rustdoc.json` file into the configured storage backend and optionally embeds them in a vector database for semantic search. It parses the JSON input, validates paths against security rules, and upsertes entries based on scope (project or global).

**Parameters:**
- `args` — A `serde_json::Value` containing:
  - `path`: Path to the `rustdoc.json` file (required).
  - `scope`: "global" or "project" (default: "global").
  - `embed`: Boolean flag to enable vector DB embedding.
  - `max_items`: Maximum number of items to ingest.
  - `crate`: Override for the crate name (defaults to "unknown_crate" if missing).
- `security` — A reference to `SecurityConfig` used to validate file paths.
- `config` — A reference to `Config` containing storage settings, vector DB options, and chunking parameters.

**Returns:**
A string describing the operation result (e.g., "Ingested 150 items into global docs store (postgres:schema_name)").

**Example:**
```rs
// Minimal usage example for documentation purposes
let args = serde_json::json!({
    "path": "/docs/rustdoc.json",
    "scope": "project",
    "embed": true,
    "crate": "my_crate"
});
engine.execute(args, &security_config, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [schema](schema.md)
- [DocsIngestRustdocJsonTool](DocsIngestRustdocJsonTool.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
