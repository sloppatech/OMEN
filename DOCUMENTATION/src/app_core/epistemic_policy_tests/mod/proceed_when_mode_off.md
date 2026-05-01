## proceed_when_mode_off

**Syntax:**
```rs
fn proceed_when_mode_off()
```

**Description:**
Executes a test case verifying that the epistemic policy correctly determines `PolicyOutcome::Proceed` when presented with signals indicating certainty escalation and repeated validation seeking, specifically when operating in "off" mode.

**Parameters:**
None

**Returns:**
N/A (Test routine)

**Example:**
```rs
// Called within a test suite to validate core policy logic.
proceed_when_mode_off();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [signals](signals.md)
- [proceed_when_disabled](proceed_when_disabled.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_single_trigger_yields_uncertainty_not_challenge](calibrated_single_trigger_yields_uncertainty_not_challenge.md)
- [calibrated_two_triggers_yields_challenge](calibrated_two_triggers_yields_challenge.md)
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
