## fmt

**Syntax:**
```rs
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
```

**Description:**
Implements the `Display` trait for this struct, serializing the internal variant of `TriggerReason` into a readable string format.

**Parameters:**
- `f` — A mutable reference to the formatting sink (`std::fmt::Formatter`), used to write the resulting string representation.

**Returns:**
A `Result` indicating success or failure during the writing process.

**Example:**
```rs
// Assuming 'reason' is an instance of TriggerReason
let formatted_string = format!("{}", reason); // Prints "certainty_escalation" if reason matches that variant
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [TriggerReason](TriggerReason.md)
- [PolicyOutcome](PolicyOutcome.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
- [EpistemicPolicy](EpistemicPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
