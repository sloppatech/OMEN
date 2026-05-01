## PolicyOutcome

**Syntax:**
```rs
enum PolicyOutcome {
    Proceed,
    ProceedWithUncertainty,
    Challenge { reasons: Vec<TriggerReason> },
    RefuseValidation { reasons: Vec<TriggerReason> },
    ExternalizeVerification { suggested_paths: Vec<String> },
    Deescalate { reasons: Vec<TriggerReason> },
}
```

**Description:**
Represents the determined policy action or recommendation following an assessment of a user's request or premise. It dictates how the system should proceed with the conversation flow.

**Parameters:**
N/A (Enum Type)

**Returns:**
N/A

**Example:**
```rs
// The system determines that the claim is likely false and needs open challenge.
let outcome = PolicyOutcome::Challenge { reasons: vec![/*...*/] };
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [TriggerReason](TriggerReason.md)
- [fmt](fmt.md)
- [ChallengeMode](ChallengeMode.md)
- [from_config](from_config.md)
- [EpistemicSignals](EpistemicSignals.md)
- [is_empty](is_empty.md)
- [EpistemicPolicy](EpistemicPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
