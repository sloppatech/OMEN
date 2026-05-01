## run_variant_search

**Syntax:**
```rs
pub async fn run_variant_search(
    eval_id: EvalId,
    config: &Config,
    variants_file: &Path,
    max_trials: usize,
    concurrency: usize,
    target_score: f64,
) -> Result<EvalSearchSummary>
```

**Description:**
Executes an automated search process by iterating through a set of configuration overrides to find a variant that meets or exceeds a specified performance threshold. The function tracks the results of each trial and persists a summary of the search run to disk.

**Parameters:**
- `eval_id` — The unique identifier of the evaluation to be executed.
- `config` — A reference to the base configuration used as the template for all trials.
- `variants_file` — A path to the file containing the list of parameter overrides to test.
- `max_trials` — The maximum number of variants to process from the input file.
- `concurrency` — The number of concurrent operations allowed during the search.
- `target_score` — The score threshold that, if reached, triggers an early exit and marks a successful run.

**Returns:**
A `Result` containing an `EvalSearchSummary` upon successful completion of the search, or an error if file I/O or evaluation processes fail.

**Example:**
```rs
let summary = run_variant_search(
    my_eval_id,
    &base_config,
    Path::new("variants.json"),
    10,
    1,
    0.95,
).await?;

println!("Search finished. Winner ID: {:?}", summary.winner_run_id);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_config_overrides](apply_config_overrides.md)
- [parse_variants_file](parse_variants_file.md)
- [set_json_dot_path](set_json_dot_path.md)
- [run_suite_search](run_suite_search.md)
<!-- OMEN:SEE_ALSO:END -->
