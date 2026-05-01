## short\_hash

**Syntax:**
```rs
fn short_hash(s: &str) -> String
```

**Description:**
Generates a truncated hexadecimal hash of the input string using SHA256, returning a fixed-length identifier.

**Parameters:**
- `s` — The string slice to be hashed.

**Returns:**
A 12-character hexadecimal string representing the first 6 bytes of the calculated SHA256 digest.

**Example:**
```rs
let input = "Hello World";
let hash_value = short_hash(input); // e.g., "3c9b8d"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [build_body](build_body.md)
- [cfg](cfg.md)
- [sys](sys.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
