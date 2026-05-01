## EpistemicSignals

**Syntax:**
```rs
pub struct EpistemicSignals {
    pub triggers: Vec<TriggerReason>,
    pub has_emotional_or_crisis: bool,
}
```

**Description:**
A container structure holding collected signals and indicators of emotional or critical state changes. It tracks specific triggering reasons observed during an interaction period.

**Parameters:**
- `triggers` — A vector containing all recorded `TriggerReason` types that activated the signal set.
- `has_emotional_or_crisis` — A boolean flag indicating if any high-priority signals (EmotionalEscalation or CrisisSignal) were detected.

**Example:**
```rs
// Create a new signals structure after processing interaction data
let current_signals = EpistemicSignals {
    triggers: vec![TriggerReason::TopicShift, TriggerReason::VolumeIncrease],
    has_emotional_or_crisis: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [TriggerReason](TriggerReason.md)
- [PolicyOutcome](PolicyOutcome.md)
- [fmt](fmt.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [is_empty](is_empty.md)
- [EpistemicPolicy](EpistemicPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
