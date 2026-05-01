## is_high_risk

**Syntax:**
```rs
fn is_high_risk(&self) -> bool
```

**Description:**
Checks if the current policy outcome represents a high-risk action or decision.

**Parameters:**
- `self` — A reference to the object containing the policy state.

**Returns:**
A boolean value indicating whether the associated `PolicyOutcome` matches any predefined high-risk states.

**Example:**
```rs
let policy = Policy{/*...*/};
if policy.is_high_risk() {
    // Handle high-risk policy outcome
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PolicyOutcome](PolicyOutcome.md)
- [label](label.md)
- [TriggerReason](TriggerReason.md)
- [fmt](fmt.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
<!-- OMEN:SEE_ALSO:END -->
