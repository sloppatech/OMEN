## ChallengeMode

**Syntax:**
```rs
ChallengeMode::Off | ChallengeMode::Calibrated | ChallengeMode::Aggressive
```

**Description:**
Defines the operational intensity level for epistemic challenge enforcement within the application core. The chosen mode determines how many triggers or what type of trigger is required to initiate a challenge response.

**Parameters:**
(None)

**Returns:**
(N/A - Enum Type)

**Example:**
```rs
let current_mode = ChallengeMode::Calibrated;
if current_mode == ChallengeMode::Aggressive {
    // Handle aggressive policy enforcement
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PolicyOutcome](PolicyOutcome.md)
- [TriggerReason](TriggerReason.md)
- [fmt](fmt.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
- [EpistemicPolicy](EpistemicPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
