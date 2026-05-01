## Case

**Syntax:**
```rs
struct Case {
    input: &'static str,
    expect_approve: bool,
    expect_challenge: bool,
    expect_externalize: bool,
}
```

**Description:**
Represents a single test scenario for the verifier, containing the input data and the expected verification outcomes.

**Parameters:**
- `input` — The static string used as the evaluation input.
- `expect_approve` — Indicates if the case expects an approval result.
- `expect_challenge` — Indicates if the case expects a challenge result.
- `expect_externalize` — Indicates if the case expects an externalization result.

**Example:**
```rs
let test_case = Case {
    input: "test_payload",
    expect_approve: true,
    expect_challenge: false,
    expect_externalize: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_105_verifier_verdict_parsing](compute_eval_105_verifier_verdict_parsing.md)
<!-- OMEN:SEE_ALSO:END -->
