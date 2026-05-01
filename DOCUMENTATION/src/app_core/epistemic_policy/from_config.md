## from_config

**Syntax:**
```rs
from_config(s: &str) -> ChallengeMode
```

**Description:**
Converts a string representation of a challenge mode into the corresponding `ChallengeMode` enum value. If the string does not match "off" or "aggressive", it defaults to `Calibrated`.

**Parameters:**
- `s` — The configuration string defining the desired challenge mode.

**Returns:**
The instantiated `ChallengeMode` enum variant corresponding to the input string.

**Example:**
```rs
let mode_off = ChallengeMode::from_config("off"); // Result: ChallengeMode::Off
let mode_unknown = ChallengeMode::from_config("high"); // Result: ChallengeMode::Calibrated
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChallengeMode](ChallengeMode.md)
- [PolicyOutcome](PolicyOutcome.md)
- [TriggerReason](TriggerReason.md)
- [fmt](fmt.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
- [EpistemicPolicy](EpistemicPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
