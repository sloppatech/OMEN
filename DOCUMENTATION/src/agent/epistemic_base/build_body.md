## build_body

**Syntax:**
```rs
fn build_body(cfg: &EpistemicPolicyConfig) -> String
```

**Description:**
Constructs the comprehensive introductory context (the "epistemic policy") for the agent by compiling behavioral modes, norms, and current operational settings into a single structured string.

**Parameters:**
- `cfg`: A reference to the `EpistemicPolicyConfig` structure containing all current policies and mode settings to be included in the prompt.

**Returns:**
A `String` containing the fully formatted text that serves as the system context or behavioral guide for the agent.

**Example:**
```rs
let config = EpistemicPolicyConfig::load_default();
let policy_prompt = build_body(&config);
// Use policy_prompt as the initial system message for the LLM call.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [short_hash](short_hash.md)
- [sys](sys.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
