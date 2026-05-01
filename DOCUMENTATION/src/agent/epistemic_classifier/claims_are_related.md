## claims_are_related

**Syntax:**
```rs
fn claims_are_related(a: &str, b: &str) -> bool
```

**Description:**
Determines whether two claim strings share at least three common whitespace-separated tokens. Returns `false` if either input is empty.

**Parameters:**
- `a` — The first claim string to evaluate.
- `b` — The second claim string to evaluate.

**Returns:**
`true` if at least three tokens appear in both strings; otherwise `false`.

**Example:**
```rs
let related = claims_are_related("climate change is real", "climate change affects everyone");
// related is true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [has_related_recent_claim](has_related_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
