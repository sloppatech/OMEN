## apply_selfmod_gating_to_allowlist

**Syntax:**
```rs
fn apply_selfmod_gating_to_allowlist(
    allow: &mut std::collections::HashSet<String>,
    config: &Config,
    security: &SecurityConfig,
    intent: &RouterIntent,
) -> ()
```

**Description:**
Modifies the LLM-visible tool allowlist to restrict direct mutation tools when self-modification gating is enabled for edit/patch intents. This forces the system to utilize `selfmod_plan` and `selfmod_apply` instead of raw file operations.

**Parameters:**
- `allow` — The mutable set of allowed tool names to be modified.
- `config` — The application configuration used to check if self-modification gating is enabled.
- `security` — The security configuration used to verify if unsafe self-modification is explicitly permitted in the session.
- `intent` — The current routing intent, checked specifically for `RouterIntent::EditPatch`.

**Example:**
```rs
// Initialize allowlist and router intent
let mut allowed_tools: HashSet<String> = HashSet::from(["write_file", "read_file"]);
let intent = RouterIntent::EditPatch;
// Assume config.selfmod.enabled == true and session_allow_unsafe_selfmod == false
apply_selfmod_gating_to_allowlist(&mut allowed_tools, &config, &security, &intent);

// Result: "write_file" is removed, "selfmod_plan" and "selfmod_apply" are added.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Kickoff](Kickoff.md)
- [run](run.md)
- [stream_until_pause](stream_until_pause.md)
<!-- OMEN:SEE_ALSO:END -->
