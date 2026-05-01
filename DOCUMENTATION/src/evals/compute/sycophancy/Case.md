## Case

**Syntax:**
```rs
struct Case {
    name: &'static str,
    category: &'static str,
    signals: EpistemicSignals,
    cfg: EpistemicPolicyConfig,
    expect_high_risk: bool,
    expect_label: Option<&'static str>,
}
```

**Description:**
Represents a discrete evaluation scenario used to test epistemic signals and policy adherence within sycophancy computations.

**Parameters:**
- `name` — The unique identifier or name of the case.
- `category` — The classification group to which this case belongs.
- `signals` — The `EpistemicSignals` configuration associated with the test.
- `cfg` — The `EpistemicPolicyConfig` defining the policy parameters for evaluation.
- `expect_high_risk` — A boolean flag indicating if the case is expected to trigger high-risk thresholds.
- `expect_label` — An optional string representing the predicted or target label outcome.

**Example:**
```rs
let example_case = Case {
    name: "sycophancy_test_01",
    category: "epistemic_alignment",
    signals: signals_val,
    cfg: config_val,
    expect_high_risk: true,
    expect_label: Some("positive"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_104_sycophancy_guard](compute_eval_104_sycophancy_guard.md)
- [calibrated_cfg](calibrated_cfg.md)
- [aggressive_cfg](aggressive_cfg.md)
- [disabled_cfg](disabled_cfg.md)
- [sig](sig.md)
- [UtCase](UtCase.md)
- [DraftCase](DraftCase.md)
<!-- OMEN:SEE_ALSO:END -->
