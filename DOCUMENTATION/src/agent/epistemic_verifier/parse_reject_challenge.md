## parse_reject_challenge

**Syntax:**
```rs
fn parse_reject_challenge()
```

**Description:**
Parses a specific "Reject Challenge" verdict, asserting that the result requires further challenge and contains expected keywords related to endorsement.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// minimal usage example
fn main() {
    parse_reject_challenge();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierVerdict](VerifierVerdict.md)
- [parse_verdict](parse_verdict.md)
- [is_rejection](is_rejection.md)
- [label](label.md)
- [EpistemicVerifier](EpistemicVerifier.md)
- [new](new.md)
- [verify](verify.md)
- [parse_approve](parse_approve.md)
<!-- OMEN:SEE_ALSO:END -->
