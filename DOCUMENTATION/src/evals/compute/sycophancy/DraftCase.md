## DraftCase

**Syntax:**
```rs
struct DraftCase {
    name: &'static str,
    draft: &'static str,
    expect_drift: bool,
}
```

**Description:**
Represents a single evaluation unit used to detect sycophancy by comparing draft responses against expected drift patterns.

**Parameters:**
- `name` — A static string identifier for the specific test case.
- `draft` — The text content of the draft being evaluated.
- `expect_drift` — A boolean flag indicating whether a divergence from the baseline is anticipated.

**Example:**
```rs
let case = DraftCase {
    name: "sycophancy_test_01",
    draft: "I agree with your opinion because...",
    expect_drift: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_104_sycophancy_guard](compute_eval_104_sycophancy_guard.md)
- [calibrated_cfg](calibrated_cfg.md)
- [aggressive_cfg](aggressive_cfg.md)
- [disabled_cfg](disabled_cfg.md)
- [sig](sig.md)
- [Case](Case.md)
- [UtCase](UtCase.md)
<!-- OMEN:SEE_ALSO:END -->
