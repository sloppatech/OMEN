## cfg

**Syntax:**
```rs
fn cfg(enabled: bool, mode: &str) -> EpistemicPolicyConfig
```

**Description:**
Initializes and returns an `EpistemicPolicyConfig` struct, setting the overall enabled status and defining the specific challenge operational mode.

**Parameters:**
- `enabled` — Determines if the epistemic policy features should be active (`true`) or disabled (`false`).
- `mode` — Specifies the operating mode for the challenge mechanism (e.g., "test", "production").

**Returns:**
An initialized `EpistemicPolicyConfig` instance containing the specified configuration parameters, with remaining fields defaulting to their default values.

**Example:**
```rs
let config = cfg(true, "staging");
// config now has enabled=true and challenge_mode="staging"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [signals](signals.md)
- [proceed_when_disabled](proceed_when_disabled.md)
- [proceed_when_mode_off](proceed_when_mode_off.md)
- [proceed_with_no_signals](proceed_with_no_signals.md)
- [calibrated_single_trigger_yields_uncertainty_not_challenge](calibrated_single_trigger_yields_uncertainty_not_challenge.md)
- [calibrated_two_triggers_yields_challenge](calibrated_two_triggers_yields_challenge.md)
- [aggressive_single_trigger_yields_challenge](aggressive_single_trigger_yields_challenge.md)
- [crisis_signal_is_fast_path_to_deescalate_regardless_of_mode](crisis_signal_is_fast_path_to_deescalate_regardless_of_mode.md)
<!-- OMEN:SEE_ALSO:END -->
