## calibrated_mode_does_not_include_aggressive_note

**Syntax:**
```rs
fn calibrated_mode_does_not_include_aggressive_note()
```

**Description:**
This function is a utility routine that ensures the base system message content remains clean when operating in "calibrated" mode, explicitly removing any mention of aggressive behavior.

**Example:**
```rs
// Call this early during agent initialization to validate system state.
calibrated_mode_does_not_include_aggressive_note();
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
