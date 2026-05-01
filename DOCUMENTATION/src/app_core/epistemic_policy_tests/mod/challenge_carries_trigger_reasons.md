## challenge_carries_trigger_reasons

**Syntax:**
```rs
fn challenge_carries_trigger_reasons()
```

**Description:**
A dedicated test function verifying that when specific trigger reasons (GrandiosityFraming and RecruitAsAuthority) are provided, the `EpistemicPolicy` correctly decides on a `Challenge` outcome containing both specified reasons.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// This function runs as a test case to validate policy logic against predefined signals.
challenge_carries_trigger_reasons();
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
