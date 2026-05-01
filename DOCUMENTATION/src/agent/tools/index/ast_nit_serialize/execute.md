## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Serializes a Rust file or code snippet into the `ast-nit` format after validating the path and applying optional filtering criteria. The function returns a formatted string containing the serialized AST and execution statistics.

**Parameters:**
- `args` — A JSON object containing configuration parameters:
  - `path` (string, required): Absolute file path to the Rust source file.
  - `symbol` (string, optional): Name of a specific symbol to extract from the file for serialization.
  - `start_line`, `end_line` (integer, optional): Line range defining the snippet scope if no symbol is provided.
  - `include_unnamed` (boolean, optional): Whether to include unnamed nodes in the AST; defaults to false.
  - `max_nodes` (integer, optional): Maximum number of AST nodes to emit before truncation; defaults to 50,000.
  - `max_output_chars` (integer, optional): Maximum character count for output; defaults to 200,000.
  - `max_leaf_text_len` (integer, optional): Maximum length of text content in leaf nodes; defaults to 80.
- `security` — Configuration object used to validate and sanitize the requested file path.
- `_config` — General application configuration (unused by this function).

**Returns:**
A formatted string containing the AST statistics header, scope information, and the serialized AST code block enclosed in markdown fences.

**Example:**
```rs
// Call with specific symbol scope
let result = execute(
    serde_json::json!({ "path": "/src/main.rs", "symbol": "main" }),
    &security_config,
    &config
).await?;

// Output format:
/* ast_nit_serialize: /src/main.rs (include_unnamed=false, nodes_emitted=42, truncated_by_nodes=0, truncated_by_chars=0)
scope: symbol=main

```ast-nit
...serialized AST content...
``` */
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [extract_line_range](extract_line_range.md)
- [AstNitSerializeTool](AstNitSerializeTool.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
