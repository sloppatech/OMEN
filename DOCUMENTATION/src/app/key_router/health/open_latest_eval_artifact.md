## open_latest_eval_artifact

**Syntax:**
```rs
fn open_latest_eval_artifact(app: &mut App, artifact: LatestEvalArtifact)
```

**Description:**
Resolves the file path for a specific evaluation artifact and opens it in the UI while hiding the Health pane.

**Parameters:**
- `app` — A mutable reference to the application instance used to access UI state and file operations.
- `artifact` — The specific type of evaluation artifact (Result, Analysis, RunLog, Stdout, or Stderr) to be opened.

**Example:**
```rs
// Opens the most recent evaluation result JSON file
open_latest_eval_artifact(&mut app, LatestEvalArtifact::Result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalArtifact](LatestEvalArtifact.md)
- [sibling_of_latest_result](sibling_of_latest_result.md)
- [handle_health_overlay](handle_health_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
