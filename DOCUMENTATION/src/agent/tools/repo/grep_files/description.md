## description

**Syntax:**
```rust
fn description(&self) -> &str
```

**Description:**
Returns a detailed usage guide for the tool, explaining that it searches file contents using regex patterns and returns matching lines with paths and line numbers. It emphasizes using this function for discovery rather than replacement and notes support for `.gitignore`, file globs, result limits, context lines, and case-insensitive search.

**Parameters:**
None.

**Example:**
```rust
let tool_desc = grep_tool.description();
// Output: "Search file contents with a regex pattern..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GrepFilesTool](GrepFilesTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
