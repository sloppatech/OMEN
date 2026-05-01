## record\_user\_turn

**Syntax:**
```rs
record_user_turn(
    &mut self, 
    user_input: &str, 
    signals: &EpistemicSignals, 
    outcome: &PolicyOutcome, 
    cfg: &EpistemicPolicyConfig
)
```

**Description:**
Records the data from a completed user turn into the internal state of the classifier. This updates various counters, streaks, and recent claim observations used for policy evaluation.

**Parameters:**
- `user_input` — The raw text string provided by the user during this turn.
- `signals` — A structure containing specific behavioral signals detected (e.g., triggers).
- `outcome` — The resulting policy outcome determined after processing the turn.
- `cfg` — The current configuration settings for the epistemic policy.

**Returns:**
None

**Example:**
```rs
// Assuming 'self' is an instance of the classifier
record_user_turn(
    &mut self, 
    "What if...", 
    &signals, 
    &outcome, 
    &config
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [certainty_score](certainty_score.md)
- [claim_fingerprint](claim_fingerprint.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
