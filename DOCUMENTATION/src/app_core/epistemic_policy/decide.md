## decide

**Syntax:**
```rs
fn decide(cfg: &EpistemicPolicyConfig, signals: &EpistemicSignals) -> PolicyOutcome
```

**Description:**
Determines the appropriate policy outcome (e.g., Challenge, Deescalate, Proceed) based on current operational configuration and observed emotional/behavioral signals.

**Parameters:**
- `cfg` — The global configuration object containing settings like challenge mode and enablement status for epistemic policies.
- `signals` — A snapshot of recent observations and behavioral triggers used to inform the decision process.

**Returns:**
A `PolicyOutcome` enum variant indicating whether the system should proceed, challenge the user, or deescalate due to detected crisis signals.

**Example:**
```rs
let outcome = decide(&config, &signals);
match outcome {
    PolicyOutcome::Challenge { reasons } => println!("User needs challenging: {:?}", reasons),
    PolicyOutcome::Deescalate { reasons } => println!("Crisis detected; initiating de-escalation."),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PolicyOutcome](PolicyOutcome.md)
- [TriggerReason](TriggerReason.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
- [fmt](fmt.md)
- [EpistemicPolicy](EpistemicPolicy.md)
<!-- OMEN:SEE_ALSO:END -->
