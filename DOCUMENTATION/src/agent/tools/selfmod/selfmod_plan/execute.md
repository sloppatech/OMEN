## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Validates and constructs a self-modification plan based on intent and file changes, performing impact analysis to identify affected code symbols. It generates validation strategies (targeted tests or fallbacks), persists the plan details, and returns a summary including diff previews and warnings.

**Parameters:**
- `args` — A JSON object containing:
  - `intent`: The high-level goal of the modification.
  - `changes`: An array of change objects specifying files to modify (requires `path` and one of `new_content`, `unified_diff`, or `search_replace_blocks`).
  - `__omen_session_id`: Optional session identifier for tracking SCP hashes.
  - `include_diff` (bool, default true): Whether to include file diffs in the output.
  - `diff_context_lines` (u64, default 3): Number of context lines for diff generation (clamped 0–10).
  - `diff_max_chars` (u64, default 20k): Maximum characters per diff preview (clamped 1k–200k).
  - `impact.max_depth` (u64, default 2): Max recursion depth for impact analysis (clamped 0–6).
  - `impact.max_nodes` (u64, default 200): Maximum nodes to include in the impact graph (clamped 1k–5k).
- `security` — A reference to `SecurityConfig` used to validate file paths against security constraints.
- `config` — A reference to `Config` containing storage backend settings and validation defaults.

**Returns:**
A formatted string summary of the created plan, including:
- Plan ID and counts of files/impact nodes.
- Top 8 affected files from the impact analysis.
- Validation commands (targeted tests or `cargo test`).
- Optional notes, warnings, and diff previews.

**Example:**
```rs
// Minimal usage example within an async context
let args = serde_json::json!({
    "intent": {"action": "add_feature"},
    "changes": [{
        "path": "/src/main.rs",
        "new_content": "// new code"
    }],
    "include_diff": true,
    "impact": { "max_depth": 2, "max_nodes": 100 }
});

let result = agent.execute(args, &security_config, &config).await?;
println!("{}", result); // Outputs plan summary and diffs
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [is_rust_source_path](is_rust_source_path.md)
- [name](name.md)
- [schema](schema.md)
- [ChangeRecord](ChangeRecord.md)
- [SelfModPlanTool](SelfModPlanTool.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
