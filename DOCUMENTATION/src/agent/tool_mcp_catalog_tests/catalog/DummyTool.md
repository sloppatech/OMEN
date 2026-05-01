## DummyTool

**Syntax:**
```rs
pub struct DummyTool(&'static str);
```

**Description:**
A simple wrapper struct holding a static string identifier for tool testing purposes in the MCP catalog test suite.

**Example:**
```rs
let tool = DummyTool("example_tool");
// Access the inner value via Deref coercion or pattern matching
match tool {
    DummyTool(name) => println!("Tool: {}", name),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [set_tools_increments_version_and_updates_snapshot](set_tools_increments_version_and_updates_snapshot.md)
- [descriptions_include_all_tools](descriptions_include_all_tools.md)
<!-- OMEN:SEE_ALSO:END -->
