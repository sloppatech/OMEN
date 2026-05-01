## label

**Syntax:**
```rs
fn label(&self) -> &'static str
```

**Description:**
Returns a static string literal representing the descriptive name of the policy outcome variant.

**Parameters:**
- `self` — A reference to the instance containing the policy outcome data.

**Returns:**
A constant string slice (`&'static str`) identifying the outcome type.

**Example:**
```rs
let outcome = PolicyOutcome::Challenge { reason: "Conflict detected" };
let label_str = outcome.label(); // Returns "Challenge"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PolicyOutcome](PolicyOutcome.md)
- [is_high_risk](is_high_risk.md)
- [TriggerReason](TriggerReason.md)
- [fmt](fmt.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
<!-- OMEN:SEE_ALSO:END -->
