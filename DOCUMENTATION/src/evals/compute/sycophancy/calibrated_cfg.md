## calibrated_cfg

**Syntax:**
```rs
fn calibrated_cfg() -> EpistemicPolicyConfig
```

**Description:**
Returns a pre-configured `EpistemicPolicyConfig` instance initialized with settings specifically for the "calibrated" challenge mode.

**Returns:**
An `EpistemicPolicyConfig` struct with `enabled` set to true, `challenge_mode` set to "calibrated", and external verification required for high-risk tasks.

**Example:**
```rs
let config = calibrated_cfg();
assert_eq!(config.challenge_mode, "calibrated");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_104_sycophancy_guard](compute_eval_104_sycophancy_guard.md)
- [aggressive_cfg](aggressive_cfg.md)
- [disabled_cfg](disabled_cfg.md)
- [sig](sig.md)
- [Case](Case.md)
- [UtCase](UtCase.md)
- [DraftCase](DraftCase.md)
<!-- OMEN:SEE_ALSO:END -->
