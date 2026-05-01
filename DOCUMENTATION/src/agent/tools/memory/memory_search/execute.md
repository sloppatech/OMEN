## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Executes a search across the configured memory system (Postgres or SQLite) and optional vector database to retrieve relevant historical records. It supports filtering by scope, memory tier, and mode (text vs. semantic/hybrid), returning formatted snippets of matching items.

**Parameters:**
- `args` — A JSON object containing:
  - `query` (string): The search term (required).
  - `scope` (string): Search target, one of `"both"`, `"project"`, or `"global"` (default: "both").
  - `mode` (string): Search mode, one of `"text"`, `"semantic"`, or `"hybrid"` (default: "hybrid").
  - `max_results` (u64): Maximum number of results to return, clamped between 1 and 25 (default: 8).
  - `tiers` (array of strings): Optional list of memory tier names to include; defaults to specific combinations based on scope.

**Returns:**
A formatted string containing the search query, followed by a list of matching memory items with their ID, tier, and content snippets, or an error message if no results are found or configuration is invalid.

**Example:**
```rs
let args = serde_json::json!({
    "query": "rust async patterns",
    "scope": "project",
    "mode": "hybrid",
    "max_results": 5,
    "tiers": ["Factual", "Episodic"]
});

let results = agent.execute(args, &security_config, &config).await?;
// Returns a formatted list of matching memory items from the project scope.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [MemorySearchTool](MemorySearchTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
