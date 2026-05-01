## is_rejection

**Syntax:**
```rs
is_rejection(&self) -> bool
```

**Description:**
Checks if the current verifier verdict indicates a rejection status, returning `true` otherwise.

**Parameters:**
- `&self` — Reference to the verifier object containing the verdict state.

**Returns:**
A boolean value that is `true` if the verdict is anything other than Approved.

**Example:**
```rs
// Assuming 'verifier' holds the current state
let rejected = verifier.is_rejection(); // true if not approved
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierVerdict](VerifierVerdict.md)
- [label](label.md)
- [EpistemicVerifier](EpistemicVerifier.md)
- [new](new.md)
- [verify](verify.md)
- [parse_verdict](parse_verdict.md)
- [parse_approve](parse_approve.md)
- [parse_reject_challenge](parse_reject_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
