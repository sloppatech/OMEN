## parse_verdict

**Syntax:**
```rs
fn parse_verdict(text: &str) -> VerifierVerdict
```

**Description:**
Parses a textual verdict string, typically from an external source, and converts it into a structured `VerifierVerdict` enum. It handles common prefixes like "APPROVE", "REJECT_EXTERNALIZE", or "REJECT_CHALLENGE".

**Parameters:**
- `text`: The raw text string containing the verdict result to be parsed.

**Returns:**
A `VerifierVerdict` enumeration value representing the structured outcome of the verification process.

**Example:**
```rs
// Example 1: Simple approval
let verdict_approve = parse_verdict("APPROVE\nSome details"); 
// Result is VerifierVerdict::Approve

// Example 2: Reject requiring externalization with a note
let verdict_externalize = parse_verdict("REJECT_EXTERNALIZE: path/to/missing_file.txt");
// Result is VerifierVerdict::RejectRequireExternalization { paths: vec!["path/to/missing_file.txt"] }

// Example 3: Reject requiring a challenge with a suggested rebuttal
let verdict_challenge = parse_verdict("REJECT_CHALLENGE: Suggested fix details");
// Result is VerifierVerdict::RejectRequireChallenge { suggested_rebuttal: "Suggested fix details" }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierVerdict](VerifierVerdict.md)
- [is_rejection](is_rejection.md)
- [label](label.md)
- [EpistemicVerifier](EpistemicVerifier.md)
- [new](new.md)
- [verify](verify.md)
- [parse_approve](parse_approve.md)
- [parse_reject_challenge](parse_reject_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
