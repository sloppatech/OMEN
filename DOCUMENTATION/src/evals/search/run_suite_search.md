## run_suite_search

**Syntax:**
```rs
pub async fn run_suite_search(
    suite_id: SuiteId,
    config: &Config,
    variants_file: &Path,
    max_trials: usize,
    concurrency: usize,
    target_score: f64,
) -> Result<EvalSuiteSearchSummary>
```

**Description:**
Executes a series of evaluation suite runs by applying parameter overrides from a specified file to find an optimal configuration. The search terminates early if a trial passes and meets the target score, or continues until all trials are exhausted.

**Parameters:**
- `suite_id` — The unique identifier for the evaluation suite to be searched.
- `config` — A reference to the base configuration used as the foundation for all trials.
- `variants_file` — A path to a file containing parameter overrides/variants to be tested.
- `max_trials` — The maximum number of variants to process from the variants file.
- `concurrency` — The number of concurrent evaluation trials to perform.
- `target_score` — The minimum score threshold required to trigger an early exit upon a successful pass.

**Returns:**
A `Result` containing an `EvalSuiteSearchSummary`, which includes trial results, the identified winner run ID, and execution metadata.

**Example:**
```rs
let summary = run_suite_search(
    my_suite_id,
    &base_config,
    Path::new("variants.json"),
    10,
    1,
    0.95,
).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_config_overrides](apply_config_overrides.md)
- [parse_variants_file](parse_variants_file.md)
- [set_json_dot_path](set_json_dot_path.md)
- [run_variant_search](run_variant_search.md)
<!-- OMEN:SEE_ALSO:END -->
