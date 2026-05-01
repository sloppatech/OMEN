## has_related_recent_claim

**Syntax:**
```rs
fn has_related_recent_claim(&self, fingerprint: &str) -> bool
```

**Description:**
Determines whether any entry in `recent_claims` has a fingerprint that is related to the specified `fingerprint`.

**Parameters:**
- `fingerprint` — The fingerprint string to compare against recent claims.

**Returns:**
`true` if at least one related claim exists, `false` otherwise.

**Example:**
```rs
if classifier.has_related_recent_claim("target_fp") {
    // Trigger related claim handling
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [claims_are_related](claims_are_related.md)
- [ClaimObservation](ClaimObservation.md)
- [EpistemicSessionState](EpistemicSessionState.md)
- [has_recent_claim](has_recent_claim.md)
- [prior_certainty_for](prior_certainty_for.md)
- [record_user_turn](record_user_turn.md)
- [DraftAssessment](DraftAssessment.md)
- [compliant](compliant.md)
<!-- OMEN:SEE_ALSO:END -->
