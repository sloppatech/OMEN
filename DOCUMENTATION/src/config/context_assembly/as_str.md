## as_str

**Syntax:**
```rs
fn as_str(self) -> &'static str
```

**Description:**
Converts the enum variant into its corresponding static string representation. This is useful for serialization or logging contexts.

**Parameters:**
- `self` — The instance of the enum variant being converted.

**Returns:**
A static string slice (`&'static str`) representing the name of the enum variant.

**Example:**
```rs
// Assuming 'context' is an instance of the enum type
let context_name = context.as_str(); // context_name will be "planning" if context was Planning::Planning
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextAssemblyProfileKind](ContextAssemblyProfileKind.md)
- [fmt](fmt.md)
- [ContextAssemblyProfileConfig](ContextAssemblyProfileConfig.md)
- [for_kind](for_kind.md)
- [default](default.md)
- [ContextAssemblyProfilesConfig](ContextAssemblyProfilesConfig.md)
- [for_kind](for_kind_2.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
