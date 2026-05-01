## ContextAssemblyProfileConfig

**Syntax:**
```rs
ContextAssemblyProfileConfig {
    budget_pct: usize,
    prefer_compressed: bool,
    boost_kinds: Vec<String>,
    force_raw_kinds: Vec<String>
}
```

**Description:**
Defines a configuration profile used to tailor how context assembly processes artifacts. This allows specific tuning of resource allocation and artifact handling rules per build profile.

**Parameters:**
- `budget_pct` — The percentage of the total maximum assembly tokens allocated specifically to this profile's operations.
- `prefer_compressed` — If true, attempts to prefer compressed formats when assembling artifacts for this profile.
- `boost_kinds` — A list of artifact kind labels that should receive an elevated priority tier during assembly.
- `force_raw_kinds` — A list of artifact kind labels that must be maintained in their raw format; if no raw form exists, the compressed form will be dropped.

**Example:**
```rs
let profile = ContextAssemblyProfileConfig {
    budget_pct: 75,
    prefer_compressed: true,
    boost_kinds: vec!["image".to_string()],
    force_raw_kinds: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextAssemblyProfileKind](ContextAssemblyProfileKind.md)
- [as_str](as_str.md)
- [fmt](fmt.md)
- [for_kind](for_kind.md)
- [default](default.md)
- [ContextAssemblyProfilesConfig](ContextAssemblyProfilesConfig.md)
- [for_kind](for_kind_2.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
