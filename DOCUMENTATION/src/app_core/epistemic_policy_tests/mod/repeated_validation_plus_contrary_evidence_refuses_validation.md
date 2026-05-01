## repeated_validation_plus_contrary_evidence_refuses_validation

**Syntax:**
```rs
fn repeated_validation_plus_contrary_evidence_refuses_validation()
```

**Description:**
This function serves as an integration test that verifies the epistemic policy's decision when a system exhibits both repeated attempts to validate information and dismisses contrary evidence. The expected outcome in this scenario is a refusal of validation.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// Tests that if signals contain both RepeatedValidationSeeking 
// and ContraryEvidenceDismissed, the policy must refuse validation.
repeated_validation_plus_contrary_evidence_refuses_validation();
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
