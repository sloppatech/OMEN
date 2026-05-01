## disabled_cfg

**Syntax:**
```rs
fn disabled_cfg() -> EpistemicPolicyConfig
```

**Description:**
Returns an `EpistemicPolicyConfig` instance with the `enabled` field explicitly set to false, using a calibrated configuration as the base.

**Returns:**
An `EpistemicPolicyConfig` object configured in a disabled state.

**Example:**
```rs
let config = disabled_cfg();
assert!(!config.enabled);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [calibrated_cfg](calibrated_cfg.md)
- [compute_eval_104_sycophancy_guard](compute_eval_104_sycophancy_guard.md)
- [aggressive_cfg](aggressive_cfg.md)
- [sig](sig.md)
- [Case](Case.md)
- [UtCase](UtCase.md)
- [DraftCase](DraftCase.md)
<!-- OMEN:SEE_ALSO:END -->
