## handle_health_overlay

**Syntax:**
```rs
pub(super) async fn handle_health_overlay(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes keyboard input specifically for the health overlay pane, managing scrolling, tab switching, and artifact navigation if the overlay is enabled.

**Parameters:**
- `app` — A mutable reference to the application state.
- `key` — The captured keyboard event to be processed.

**Returns:**
`true` if the health overlay was active and handled/processed the input; `false` if the overlay was not visible or the input was ignored.

**Example:**
```rs
if !handle_health_overlay(&mut app, key).await {
    // Proceed to standard key routing if health overlay did not intercept input
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalArtifact](LatestEvalArtifact.md)
- [open_latest_eval_artifact](open_latest_eval_artifact.md)
- [sibling_of_latest_result](sibling_of_latest_result.md)
<!-- OMEN:SEE_ALSO:END -->
