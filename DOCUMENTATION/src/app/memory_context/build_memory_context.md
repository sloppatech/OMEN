## build_memory_context

**Syntax:**
```rs
pub(super) async fn build_memory_context(&self, query: &str) -> String
```

**Description:**
Constructs a formatted string containing relevant memory snippets by searching either Postgres or SQLite backends based on the provided configuration. It filters results by project/global scope and specific tiers (Factual, Episodic), limits the output length, and formats it for use in an AI context window.

**Parameters:**
- `query` — The search query string used to match against memory content and tags via full-text search.

**Returns:**
A formatted string containing up to 12 numbered snippets prefixed with "Relevant memory:\n", or an empty string if the feature is disabled, no matches are found, or a connection error occurs.

**Example:**
```rs
// Usage within an async context
let ctx = build_memory_context(&self, "rust concurrency patterns").await;
println!("{}", ctx);
// Output might look like:
// Relevant memory:
// 1. [Factual] Rust ensures memory safety without garbage collection...
// 2. [Episodic] User configured tokio runtime for async operations...
```
