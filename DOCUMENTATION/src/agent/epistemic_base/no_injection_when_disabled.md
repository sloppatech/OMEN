## no_injection_when_disabled

**Syntax:**
```rs
fn no_injection_when_disabled()
```

**Description:**
Performs an assertion check to ensure that the system message content does not contain injection markers when certain features are disabled. This is typically used during initialization or setup phases.

**Example:**
```rs
// Run this function early in startup code
no_injection_when_disabled();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [cfg](cfg.md)
- [sys](sys.md)
- [build_section](build_section.md)
- [build_body](build_body.md)
- [short_hash](short_hash.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
