## parse_reject_externalize

**Syntax:**
```rs
fn parse_reject_externalize()
```

**Description:**
This helper function verifies that parsing the specific "REJECT_EXTERNALIZE" verdict message correctly maps to the `VerifierVerdict::RejectRequireExternalization` enumeration variant. It is typically used within unit tests.

**Parameters:**
- None

**Returns:**
None (performs an internal assertion).

**Example:**
```rs
// Call this function during testing setup
parse_reject_externalize();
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
