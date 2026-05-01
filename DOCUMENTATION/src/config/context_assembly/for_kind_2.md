## for_kind

**Syntax:**
```rs
for_kind(self, kind: ContextAssemblyProfileKind): &ContextAssemblyProfileConfig
```

**Description:**
Retrieves a reference to the configuration profile specific to the given assembly context kind.

**Parameters:**
- `kind` — The desired type of configuration profile (e.g., Planning, Debugging).

**Returns:**
A constant reference (`&`) to the matching `ContextAssemblyProfileConfig`.

**Example:**
```rs
let config = self.for_kind(ContextAssemblyProfileKind::Planning);
// Use 'config' for planning-specific settings
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextAssemblyProfileKind](ContextAssemblyProfileKind.md)
- [ContextAssemblyProfileConfig](ContextAssemblyProfileConfig.md)
- [for_kind](for_kind.md)
- [as_str](as_str.md)
- [fmt](fmt.md)
- [default](default.md)
- [ContextAssemblyProfilesConfig](ContextAssemblyProfilesConfig.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
