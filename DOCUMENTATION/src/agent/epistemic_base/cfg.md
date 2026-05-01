## cfg

**Syntax:**
```rs
fn cfg(enabled: bool, mode: &str) -> EpistemicPolicyConfig
```

**Description:**
Creates and returns an initialized `EpistemicPolicyConfig` struct instance, setting the enabled state and challenge operational mode.

**Parameters:**
- `enabled` — A boolean indicating whether the policy should be active.
- `mode` — A string slice specifying the operating mode (e.g., "challenge").

**Returns:**
An `EpistemicPolicyConfig` struct populated with the provided settings and default values for other fields.

**Example:**
```rs
let config = cfg(true, "challenge");
// config.enabled is true
// config.challenge_mode is "challenge"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [build_body](build_body.md)
- [short_hash](short_hash.md)
- [sys](sys.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
