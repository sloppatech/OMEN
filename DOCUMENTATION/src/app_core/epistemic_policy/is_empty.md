## is_empty

**Syntax:**
```rs
is_empty(&self) -> bool
```

**Description:**
Checks if the internal collection of triggers is empty, returning true if no triggers are present.

**Parameters:**
- `self` — A reference to the object instance containing the trigger list.

**Returns:**
A boolean value indicating whether the trigger collection is empty.

**Example:**
```rs
let policy = Policy::new();
if policy.is_empty() {
    // Handle case where no triggers are configured
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PolicyOutcome](PolicyOutcome.md)
- [TriggerReason](TriggerReason.md)
- [fmt](fmt.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [EpistemicPolicy](EpistemicPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
