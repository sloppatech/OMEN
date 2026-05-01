## deescalation_draft_requires_grounding_language

**Syntax:**
```rs
fn deescalation_draft_requires_grounding_language()
```

**Description:**
This function demonstrates that drafts lacking grounding language (e.g., "You're absolutely right...") cause a policy drift when attempting to de-escalate, while grounded drafts ("Take a breath and step back...") do not.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// This function runs assertions internally to test the classifier behavior.
deescalation_draft_requires_grounding_language();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EpistemicSessionState](EpistemicSessionState.md)
- [HeuristicClassifier](HeuristicClassifier.md)
- [classify_assistant_draft](classify_assistant_draft.md)
- [classify_assistant_draft](classify_assistant_draft_2.md)
- [ClaimObservation](ClaimObservation.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
