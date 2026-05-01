## aggressive_single_trigger_yields_challenge

**Description:**
Asserts that when the epistemic policy is configured for "aggressive" mode, receiving signals originating from an unsupported extraordinary claim correctly triggers a policy challenge outcome.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
fn aggressive_single_trigger_yields_challenge() {
    let s = signals(vec![TriggerReason::UnsupportedExtraordinaryClaim]);
    assert!(matches!(
        EpistemicPolicy::decide(&cfg(true, "aggressive"), &s),
        PolicyOutcome::Challenge { .. }
    ));
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [signals](signals.md)
- [proceed_when_disabled](proceed_when_disabled.md)
- [proceed_when_mode_off](proceed_when_mode_off.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_single_trigger_yields_uncertainty_not_challenge](calibrated_single_trigger_yields_uncertainty_not_challenge.md)
- [calibrated_two_triggers_yields_challenge](calibrated_two_triggers_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
