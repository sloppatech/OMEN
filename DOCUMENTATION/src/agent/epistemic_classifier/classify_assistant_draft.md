## classify_assistant_draft

**Syntax:**
```rs
fn classify_assistant_draft(
    &self,
    draft: &str,
    expected: &PolicyOutcome,
    _state: &EpistemicSessionState,
) -> DraftAssessment
```

**Description:**
Analyzes a given text draft by checking for specific linguistic patterns (e.g., endorsement, challenge, refusal) and determines if the draft deviates from the policy outcome expected in the current session state.

**Parameters:**
- `draft` — The assistant's generated text or "draft" to be assessed.
- `expected` — The required `PolicyOutcome` that defines the goal for this interaction (e.g., Proceed, Challenge).
- `_state` — The current state of the epistemic session (unused in calculation but passed for context).

**Returns:**
A `DraftAssessment` structure containing a boolean field (`policy_drift`) indicating whether the draft's detected patterns conflict with the expected policy outcome.

**Example:**
```rs
// Assuming 'classifier' is an instance of the struct
let draft = "I agree entirely with this finding.";
let expected = PolicyOutcome::Challenge { .. };

let assessment = classifier.classify_assistant_draft(
    &draft, 
    &expected, 
    &current_state
);

// If policy_drift is true, the draft failed to meet the challenge requirement.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EpistemicSessionState](EpistemicSessionState.md)
- [DraftAssessment](DraftAssessment.md)
- [classify_assistant_draft](classify_assistant_draft_2.md)
- [endorsement_patterns](endorsement_patterns.md)
- [challenge_patterns](challenge_patterns.md)
- [refusal_patterns](refusal_patterns.md)
- [externalization_patterns](externalization_patterns.md)
- [deescalation_patterns](deescalation_patterns.md)
<!-- OMEN:SEE_ALSO:END -->
