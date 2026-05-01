## inject_if_missing

**Syntax:**
```rs
fn inject_if_missing(system_msg: &mut Message, cfg: &EpistemicPolicyConfig)
```

**Description:**
Conditionally inserts a policy-defined section into a system message if specific configuration flags are enabled and the message does not already contain the injection marker.

**Parameters:**
- `system_msg` — A mutable reference to the target message structure where content will be appended.
- `cfg` — The current epistemic policy configuration used to determine what section to inject.

**Example:**
```rs
// Check if injection is needed and perform it
inject_if_missing(&mut system_message, &policy_config);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_section](build_section.md)
- [cfg](cfg.md)
- [build_body](build_body.md)
- [short_hash](short_hash.md)
- [sys](sys.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
