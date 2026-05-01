# Module: `src/evals`

## Purpose
This module orchestrates evaluation runs for system behaviors, specifically supporting experiments like menu toggle validation. It handles execution dispatch, result persistence to disk, and post-run analysis generation. The workflow includes computing test cases based on `EvalId`, storing results in structured JSON formats, and maintaining a pointer (`LatestEvalPointer`) to the most recent run for quick retrieval of summaries and logs.

## Architecture
The core flow begins with `run_eval`, which initializes metadata, executes logic via `compute_eval` (dispatching to specific implementations like `compute_exp001_menu_toggle`), and captures results into an `EvalResult`. Results are serialized using `write_json` and tracked via `load_latest_pointer` and `write_json` operations on the evaluation root. Analysis is performed asynchronously by `analyze_result`, which inspects failures to produce an `EvalAnalysis` with root causes. Path management relies on repository detection (`repo_root_dir`) and relative resolution (`resolve_pointer_path`). Configuration merging utilizes `apply_config_overrides` and variant parsing uses `parse_variants_file`.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`EvalId`](mod/EvalId.md) | `enum` | Defines unique identifiers for evaluation scenarios within the system. Currently contains a single variant representing a menu toggle experiment. |
| [`analyze_eval_run`](mod/analyze_eval_run.md) | `fn` | Asynchronously analyzes an evaluation result by loading `result.json` from the specific run directory and generating a summary analysis. It optionally attempts to load `run.log` for heuristic evidence and updates the global `latest.json` pointer if it references the current run. |
| [`analyze_result`](mod/analyze_result.md) | `fn` | Analyzes an `EvalResult` to generate a structured `EvalAnalysis` containing a human-readable summary, identified root causes for failures, and actionable next steps. It automatically detects specific failure patterns (e.g., missing security menus or label mismatches) to provide targeted debugging guidance. |
| [`append_audit_line`](mod/append_audit_line.md) | `fn` | Appends a new JSON line to the `audit.jsonl` file within the health logs directory. The function creates a log entry containing the current UTC timestamp, the provided category, and the entry text. |
| [`apply_config_overrides`](mod/apply_config_overrides.md) | `fn` | Applies configuration overrides to a base instance by merging JSON values and deserializing the result. |
| [`as_str`](mod/as_str.md) | `fn` | Returns the string identifier corresponding to the current `EvalId` variant. |
| [`compute_eval`](mod/compute_eval.md) | `fn` | Dispatches the appropriate evaluation computation logic based on the provided `EvalId`. It currently routes the request for menu toggle evaluations to their specific implementation. |
| [`compute_exp001_menu_toggle`](mod/compute_exp001_menu_toggle.md) | `fn` | Executes a validation routine that verifies the correctness of "Require Confirm" and "Restrict to CWD" menu labels within the Security submenu under various configuration states. It iterates through all combinations of confirmation requirements and current working directory restrictions, comparing generated UI text against expected formats to calculate an evaluation score. |
| [`evals_root_dir`](mod/evals_root_dir.md) | `fn` | Returns the file system path to the directory where evaluation results are stored. It constructs a relative path by appending "evals" to a hidden ".omen" directory. |
| [`load_analysis_from_pointer`](mod/load_analysis_from_pointer.md) | `fn` | Asynchronously loads an `EvalAnalysis` from a file path stored within the provided `LatestEvalPointer`. Returns `None` if the analysis path is missing, the file cannot be read, or the file contents fail to deserialize. |
| [`load_latest_pointer`](mod/load_latest_pointer.md) | `fn` | Asynchronously reads the `latest.json` file from the evaluation root directory and deserializes it into an `Option<LatestEvalPointer>`. Returns `None` if the file does not exist or contains invalid JSON. |
| [`load_result_from_pointer`](mod/load_result_from_pointer.md) | `fn` | Asynchronously reads the evaluation result file specified by `ptr.result_path` and deserializes it from JSON into an `EvalResult`. Returns `None` if the file cannot be read or if the content is not valid JSON. |
| [`make_run_id`](mod/make_run_id.md) | `fn` | Generates a unique run identifier by combining the current UTC timestamp and the current process ID. This ensures distinct IDs for different execution instances or concurrent runs. |
| [`parse`](mod/parse.md) | `fn` | Attempts to parse a string into an `EvalId` enum variant by matching specific case-insensitive identifiers for the menu toggle action. Returns the corresponding enum value if recognized, or `None` otherwise. |
| [`parse_variants_file`](mod/parse_variants_file.md) | `fn` | Parses a YAML or JSON byte slice containing a list of variant definitions and converts them into a vector of maps where dot-notation paths map to JSON values. It supports both direct object mappings and objects wrapped under an `overrides` key. |
| [`path_relative_to_repo_root`](mod/path_relative_to_repo_root.md) | `fn` | Resolves a file system path to be relative to the repository root directory if possible. If the prefix match fails, it returns the original absolute path as a string. |
| [`repo_root_dir`](mod/repo_root_dir.md) | `fn` | Returns the canonical path of the Git repository root directory if the current location is within a Git repository. If not, it returns the canonicalized path of the current working directory. |
| [`resolve_pointer_path`](mod/resolve_pointer_path.md) | `fn` | Resolves a pointer path by combining it with the repository root directory if the path is relative, or returns absolute paths unchanged. Used to normalize file references within the repository context. |
| [`run_dir`](mod/run_dir.md) | `fn` | Constructs and returns the full path to a specific run directory by joining the evaluation root, the evaluation ID, and the run ID. This function assumes that `eval_id` represents a subdirectory of the root and `run_id` is a subdirectory within that specific evaluation folder. |
| [`run_eval`](mod/run_eval.md) | `fn` | Executes a specific evaluation identified by `eval_id` using the provided configuration, capturing metadata such as code revision and environment state. It persists the result to disk, optionally performs analysis, updates the latest run pointer, and returns status flags indicating success or failure based on strict mode settings. |
| [`run_variant_search`](mod/run_variant_search.md) | `fn` | Orchestrates a sequential search through variant configurations to identify the best performing trial for a specific evaluation. It reads variants from a file, applies overrides against a base config, and runs evaluations until a target score is met or trials are exhausted. |
| [`search_run_dir`](mod/search_run_dir.md) | `fn` | Constructs and returns the directory path for a specific search run within the evals root directory. |
| [`set_json_dot_path`](mod/set_json_dot_path.md) | `fn` | Traverses a JSON object structure using a dot-notation path to update an existing field with a new value. It requires the target field to already exist in the hierarchy; otherwise, it returns an error indicating which key is missing or unknown. |
| [`try_git_revision`](mod/try_git_revision.md) | `fn` | Executes the `git rev-parse HEAD` command to retrieve the current commit hash. Returns the trimmed hash string if git is available and successful, otherwise returns "unknown". |
| [`write_json`](mod/write_json.md) | `fn` | Asynchronously serializes the provided value `v` into a formatted JSON string and writes it to the specified file path. This function automatically creates any missing parent directories for the target path before writing. |
| [`EvalAnalysis`](mod/EvalAnalysis.md) | `struct` | Represents the structured output of an evaluation analysis, containing metadata and actionable insights. It aggregates versioning identifiers with a textual summary, identified root causes, suggested remediation steps, and notes for future reference. |
| [`EvalComputation`](mod/EvalComputation.md) | `struct` | Represents the complete result of an evaluation process. It aggregates execution status, numerical scoring, detailed metric data, and any error messages encountered. |
| [`EvalResult`](mod/EvalResult.md) | `struct` | Represents the complete result of an evaluation run, containing metadata, execution status, and detailed scoring information. This struct aggregates all context and outcomes required to reproduce or analyze a specific model evaluation. |
| [`EvalSearchSummary`](mod/EvalSearchSummary.md) | `struct` | Represents a summary record of an evaluation search run, containing configuration parameters, timing data, and the outcomes of individual trials. |
| [`EvalSearchTrialSummary`](mod/EvalSearchTrialSummary.md) | `struct` | Represents a summary of an evaluation search trial containing identifiers and results. |
| [`LatestEvalPointer`](mod/LatestEvalPointer.md) | `struct` | Represents a pointer to the most recent evaluation results within an execution context. It contains metadata identifying the specific evaluation and run, along with file paths to access the generated artifacts. |
| [`RunEvalOptions`](mod/RunEvalOptions.md) | `struct` | Configuration options for running and evaluating chess positions or games. This struct controls evaluation strictness, analysis triggers, metadata storage, FEN variants, and state updates. |

## Dependencies
- `anyhow`
- `crate::app_core`
- `crate::config`
- `crate::ui`
- `serde`
- `std::collections`
- `std::path`
- `tokio::io`


## Entry Points
- **run_eval**: Primary function to execute a specific evaluation identified by `eval_id`, handling configuration, persistence, and status reporting. - **compute_eval**: Dispatches computation logic based on the provided `EvalId`. - **parse / as_str**: Interface for converting between string identifiers and `EvalId` enum variants. - **analyze_result**: Generates structured analysis from an existing `EvalResult`. - **run_variant_search**: Orchestrates searching through variant configurations to find optimal trials. - **evals_root_dir / run_dir**: Utility functions for constructing paths to evaluation artifacts. - **load_latest_pointer / load_analysis_from_pointer**: Accessors for retrieving the state of the most recent evaluation run.
