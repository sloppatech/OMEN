## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Executes a query to list ingested documentation items across specified scopes (project or global). It aggregates results from available databases based on the provided `scope` argument and returns a formatted summary of ingested crates.

**Parameters:**
- `args` — A JSON value containing the execution parameters; specifically expects a `"scope"` key to determine which database(s) to query.
- `_security` — The security configuration (unused in this function).
- `_config` — The global application configuration (unused in this function).

**Returns:**
A string containing a formatted list of ingested items per crate, or "No docs databases found." if no databases are accessible.

**Example:**
```rs
// Execute with project scope only
execute(serde_json::json!({ "scope": "project" }), &config.security, &config).await?;

// Execute with both global and project scopes (default behavior for invalid scope)
execute(serde_json::json!({ "scope": "invalid_scope" }), &config.security, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsListIngestedTool](DocsListIngestedTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
