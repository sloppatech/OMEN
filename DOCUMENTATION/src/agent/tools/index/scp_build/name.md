## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Returns the unique identifier string for the SCP build tool instance.

**Returns:**
A static string slice containing "scp_build".

**Example:**
```rs
let tool = get_tool();
assert_eq!(tool.name(), "scp_build");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [parse_file_ranges](parse_file_ranges.md)
- [ranges_for_file](ranges_for_file.md)
- [normalize_ranges](normalize_ranges.md)
<!-- OMEN:SEE_ALSO:END -->
