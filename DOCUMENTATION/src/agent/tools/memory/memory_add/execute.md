## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Stores a new memory item into the configured storage backend (PostgreSQL or SQLite) based on provided parameters. If enabled in configuration, it also embeds and stores the content in the vector database for semantic search.

**Parameters:**
- `args` — A JSON object containing:
    - `tier`: The memory tier (required).
    - `scope`: The scope of the memory (default "project", optional).
    - `content`: The text content to store (required).
    - `tags`: An array of string tags (optional, defaults to empty).
    - `embed`: Boolean flag to enable vector embedding storage (optional, default false).
- `_security` — Security configuration reference used for validation.
- `config` — System configuration including memory settings and storage backend details.

**Returns:**
A formatted string confirming the successful storage of the item, including its ID, tier, and scope.

**Example:**
```rs
// Example call to store a high-priority global memory with tags
let args = serde_json::json!({
    "tier": "high",
    "scope": "global",
    "content": "Critical security protocol update.",
    "tags": ["security", "protocol"],
    "embed": true
});

// Execute the function within an async context
let result = memory_tool.execute(args, &sec_config, &config).await?;
println!("{}", result); 
// Output: Stored memory item: 550e8400-e29b-41d4-a716-446655440000 (tier=high, scope=global)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [MemoryAddTool](MemoryAddTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
