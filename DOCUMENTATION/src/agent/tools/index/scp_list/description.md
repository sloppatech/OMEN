## description

**Syntax:**
```rs
fn (&self) -> &str;
```

**Description:**
Returns a descriptive string explaining that this method lists Structured Context Packages (SCP). It indicates the tool prioritizes DB-backed inventory data before scanning the default `./SCP` output directory.

**Example:**
```rs
let desc = scp_tool.description();
// desc == "List Structured Context Packages (SCP)..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpListTool](ScpListTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
