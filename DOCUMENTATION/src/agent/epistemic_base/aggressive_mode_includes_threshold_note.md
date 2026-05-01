## aggressive_mode_includes_threshold_note

**Syntax:**
```rs
fn aggressive_mode_includes_threshold_note()
```

**Description:**
Ensures that the base system message includes an "AGGRESSIVE" threshold note when running in aggressive mode, failing if the content is missing.

**Example:**
```rs
// Called during initialization phase to verify logging setup.
aggressive_mode_includes_threshold_note();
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
