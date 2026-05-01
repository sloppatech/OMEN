## render_scp_as_prompt

**Syntax:**
```rs
fn render_scp_as_prompt(val: &serde_json::Value) -> String
```

**Description:**
Formats a JSON context value into an SCP-structured prompt string containing hash metadata, token estimates, and formatted supplements or code items for internal agent use.

**Parameters:**
- `val` — A serde_json::Value containing the context data with optional fields: `hash`, `representation`, `stats.total_tokens_est`, `supplements`, and `items`.

**Returns:**
Formatted string wrapped in `<scp>` tags, including metadata headers, token estimates, and code/AST content blocks from supplements or items.

**Example:**
```rs
let context = serde_json::json!({
    "hash": "abc123",
    "representation": "full-text",
    "stats": { "total_tokens_est": 500 },
    "supplements": [],
    "items": []
});

let prompt = render_scp_as_prompt(&context);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpLoadTool](ScpLoadTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [render_scp_summary](render_scp_summary.md)
<!-- OMEN:SEE_ALSO:END -->
