## has_recent_claim

**Syntax:**
```rs
has_recent_claim(&self, fingerprint: &str) -> bool
```

**Description:**
Checks if the agent's record of recent claims contains a claim matching the provided fingerprint.

**Parameters:**
- `fingerprint` — The unique string identifier (fingerprint) of the claim to check for.

**Returns:**
A boolean indicating whether a recent claim with that specific fingerprint was found.

**Example:**
```rs
// Checks if we have recently processed a claim with this fingerprint
let has_claimed = agent.has_recent_claim("ClaimID123"); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
- [EpistemicClassifier](EpistemicClassifier.md)
- [HeuristicClassifier](HeuristicClassifier.md)
<!-- OMEN:SEE_ALSO:END -->
