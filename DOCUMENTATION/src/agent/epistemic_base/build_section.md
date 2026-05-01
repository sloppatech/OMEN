## build_section

**Syntax:**
```rs
fn build_section(cfg: &EpistemicPolicyConfig) -> String
```

**Description:**
Generates a formatted string representing an epistemic policy section by building the content, hashing it, and prefixing the output with a unique marker.

**Parameters:**
- `cfg` — The configuration object containing the policy details used to build the section body.

**Returns:**
A structured `String` containing the predefined marker, a short hash of the body, and the full section content.

**Example:**
```rs
let config = EpistemicPolicyConfig::load_from_file("policy.json");
let section = build_section(&config);
// section now contains the formatted policy block ready for inclusion in a document.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_body](build_body.md)
- [short_hash](short_hash.md)
- [cfg](cfg.md)
- [inject_if_missing](inject_if_missing.md)
- [sys](sys.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
