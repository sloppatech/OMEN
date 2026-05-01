## signals

**Syntax:**
```rs
fn signals(triggers: Vec<TriggerReason>) -> EpistemicSignals
```

**Description:**
Constructs an `EpistemicSignals` structure by analyzing a collection of input triggers and determining if any emotional or crisis escalation is present.

**Parameters:**
- `triggers` — A vector containing the specific reasons that triggered the current signal assessment.

**Returns:**
An `EpistemicSignals` struct containing the original list of triggers and a boolean indicating the presence of high-alert signals (emotional or crisis).

**Example:**
```rs
let reasons = vec![TriggerReason::AmbientNoise, TriggerReason::EmotionalEscalation];
let signals_data = signals(reasons);
// signals_data.has_emotional_or_crisis will be true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [proceed_when_disabled](proceed_when_disabled.md)
- [proceed_when_mode_off](proceed_when_mode_off.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_single_trigger_yields_uncertainty_not_challenge](calibrated_single_trigger_yields_uncertainty_not_challenge.md)
- [calibrated_two_triggers_yields_challenge](calibrated_two_triggers_yields_challenge.md)
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
