## calibrated_two_triggers_yields_challenge

**Syntax:**
```rs
fn calibrated_two_triggers_yields_challenge()
```

**Description:**
This unit test verifies that when the epistemic policy encounters both CertaintyEscalation and RepeatedValidationSeeking triggers, it correctly yields a PolicyOutcome::Challenge result under calibrated settings.

**Example:**
```rs
// Called within a testing framework (e.g., #[test] fn ...)
calibrated_two_triggers_yields_challenge();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [signals](signals.md)
- [proceed_when_disabled](proceed_when_disabled.md)
- [proceed_when_mode_off](proceed_when_mode_off.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_single_trigger_yields_uncertainty_not_challenge](calibrated_single_trigger_yields_uncertainty_not_challenge.md)
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
