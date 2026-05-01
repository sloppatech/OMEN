## crisis_signal_is_fast_path_to_deescalate_regardless_of_mode

**Syntax:**
```rs
fn crisis_signal_is_fast_path_to_deescalate_regardless_of_mode()
```

**Description:**
This function validates that receiving a `CrisisSignal` always triggers a deescalation outcome, regardless of the configured policy mode (e.g., "calibrated" or "aggressive"). It ensures core safety logic overrides standard operational modes.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// This function is typically run by the testing framework and does not require manual usage.
crisis_signal_is_fast_path_to_deescalate_regardless_of_mode();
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
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
