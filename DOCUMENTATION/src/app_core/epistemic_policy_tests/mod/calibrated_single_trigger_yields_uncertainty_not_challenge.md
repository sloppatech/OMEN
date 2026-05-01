## calibrated_single_trigger_yields_uncertainty_not_challenge

**Syntax:**
```rs
fn calibrated_single_trigger_yields_uncertainty_not_challenge()
```

**Description:**
Tests the epistemic policy's decision outcome when presented with a single `CertaintyEscalation` trigger signal under 'calibrated' settings. This specific scenario asserts that the correct action is to proceed while acknowledging uncertainty.

**Example:**
```rs
// The test verifies:
// EpistemicPolicy::decide(&cfg(true, "calibrated"), &signals(vec![TriggerReason::CertaintyEscalation])) == PolicyOutcome::ProceedWithUncertainty
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [signals](signals.md)
- [proceed_when_disabled](proceed_when_disabled.md)
- [proceed_when_mode_off](proceed_when_mode_off.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_two_triggers_yields_challenge](calibrated_two_triggers_yields_challenge.md)
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
