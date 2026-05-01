## VerifierVerdict

**Syntax:**
```rs
enum VerifierVerdict {
    Approve,
    RejectRequireChallenge { suggested_rebuttal: String },
    RejectRequireExternalization { paths: Vec<String> },
}
```

**Description:**
Represents the final determination made by an epistemic verifier regarding a submitted claim or artifact.

**Parameters:**
N/A (This is an enumeration type)

**Returns:**
N/A

**Example:**
```rs
let verdict = VerifierVerdict::RejectRequireChallenge { suggested_rebuttal: "Provide more source material.".into() };
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [is_rejection](is_rejection.md)
- [label](label.md)
- [EpistemicVerifier](EpistemicVerifier.md)
- [new](new.md)
- [verify](verify.md)
- [parse_verdict](parse_verdict.md)
- [parse_approve](parse_approve.md)
- [parse_reject_challenge](parse_reject_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
