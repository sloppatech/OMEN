## proceed_when_disabled

**Syntax:**
```rs
fn proceed_when_disabled()
```

**Description:**
This utility function runs a unit test assertion verifying that the epistemic policy correctly determines the outcome should `Proceed` when triggered by certainty escalation, regardless of specific configuration flags.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// Call this function within an appropriate #[test] module
proceed_when_disabled();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [signals](signals.md)
- [proceed_when_mode_off](proceed_when_mode_off.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_single_trigger_yields_uncertainty_not_challenge](calibrated_single_trigger_yields_uncertainty_not_challenge.md)
- [calibrated_two_triggers_yields_challenge](calibrated_two_triggers_yields_challenge.md)
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
