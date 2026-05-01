## descriptions_include_all_tools

**Syntax:**
```rs
fn descriptions_include_all_tools()
```

**Description:**
Verifies that the `descriptions` method of an `McpToolCatalog` instance correctly includes formatted entries for all registered tools. This unit test ensures that tool names are prefixed with a dash and colon within the generated string output.

**Example:**
```rs
let cat = McpToolCatalog::new();
cat.set_tools(vec![Arc::new(DummyTool("a")), Arc::new(DummyTool("b"))]);
let d = cat.descriptions();
assert!(d.contains("- a:"));
assert!(d.contains("- b:"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DummyTool](DummyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [set_tools_increments_version_and_updates_snapshot](set_tools_increments_version_and_updates_snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
