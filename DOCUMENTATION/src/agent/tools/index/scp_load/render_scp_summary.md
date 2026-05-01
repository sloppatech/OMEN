## render_scp_summary

**Syntax:**
```rs
fn render_scp_summary(path: &std::path::Path, val: &serde_json::Value) -> String
```

**Description:**
Generates a formatted text summary of an SCP (Source Code Processing) entry based on its JSON metadata and file path. It aggregates statistics such as token estimates, item counts, and optional configuration details into a human-readable report structure.

**Parameters:**
- `path` — The file system path associated with the SCP entry to be included in the output header.
- `val` — A JSON value (`serde_json::Value`) containing keys like `hash`, `representation`, `stats`, `options`, `supplements`, and `items`.

**Returns:**
A single `String` containing the formatted summary, including sections for metadata, options, supplement blocks, and detailed file listings.

**Example:**
```rs
// Usage with a mock JSON value
let summary = render_scp_summary(
    Path::new("/workspace/src/main.rs"),
    &serde_json::json!({
        "hash": "a1b2c3",
        "representation": "full",
        "stats": { "total_tokens_est": 500, "supplement_blocks": 1 },
        "items": [
            {
                "meta": { 
                    "path": "/workspace/src/main.rs",
                    "ext": "rs",
                    "code_truncated": false,
                    "code_tokens_est": 450,
                    "ast_tokens_est": 120 
                },
                "body": { "ast_nit": true }
            }
        ]
    })
);
// Returns a formatted string starting with "SCP a1b2c3" and listing the file details.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpLoadTool](ScpLoadTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [render_scp_as_prompt](render_scp_as_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
