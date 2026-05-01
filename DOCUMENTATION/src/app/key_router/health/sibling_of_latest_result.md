## sibling_of_latest_result

**Syntax:**
```rs
fn sibling_of_latest_result(app: &App, file_name: &str) -> Option<String>
```

**Description:**
Constructs a path to a file located in the same directory as the most recent evaluation result.

**Parameters:**
- `app` — The application instance containing the UI state and latest evaluation path.
- `file_name` — The name of the sibling file to be joined with the parent directory of the latest result.

**Returns:**
An `Option<String>` containing the constructed path, or `None` if the latest evaluation path is empty or unavailable.

**Example:**
```rs
// If app.ui_state.latest_eval_result_path is "/data/results/last.txt"
let sibling = sibling_of_latest_result(&app, "report.pdf");
// sibling is Some("/data/results/report.pdf")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_health_overlay](handle_health_overlay.md)
- [LatestEvalArtifact](LatestEvalArtifact.md)
- [open_latest_eval_artifact](open_latest_eval_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
