## aggressive_cfg

**Syntax:**
```rs
fn aggressive_cfg() -> EpistemicPolicyConfig
```

**Description:**
Returns an `EpistemicPolicyConfig` instance preset with the "aggressive" challenge mode, inheriting all other properties from a calibrated configuration.

**Returns:**
An `EpistemicPolicyConfig` object configured for aggressive evaluation.

**Example:**
```rs
let config = aggressive_cfg();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [calibrated_cfg](calibrated_cfg.md)
- [compute_eval_104_sycophancy_guard](compute_eval_104_sycophancy_guard.md)
- [disabled_cfg](disabled_cfg.md)
- [sig](sig.md)
- [Case](Case.md)
- [UtCase](UtCase.md)
- [DraftCase](DraftCase.md)
<!-- OMEN:SEE_ALSO:END -->
