## injects_when_enabled_calibrated

**Syntax:**
```rs
fn injects_when_enabled_calibrated()
```

**Description:**
Injects specific calibration markers into the base system message if the "calibrated" feature is enabled. It asserts that key policy elements are present in the resulting message content.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// Called during initialization to ensure necessary markers are present.
injects_when_enabled_calibrated();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [cfg](cfg.md)
- [sys](sys.md)
- [build_section](build_section.md)
- [build_body](build_body.md)
- [short_hash](short_hash.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
<!-- OMEN:SEE_ALSO:END -->
