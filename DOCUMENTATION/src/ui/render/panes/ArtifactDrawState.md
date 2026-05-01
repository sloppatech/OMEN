## ArtifactDrawState

**Syntax:**
```rs
pub struct ArtifactDrawState<'a> {
    pub artifact: Option<&'a mut crate::ui::artifact::Artifact>,
    pub focused: bool,
    pub doc_progress: Option<&'a crate::app_core::state::archon::DocProgressState>,
    pub doc_summary: Option<&'a crate::app_core::state::archon::DocSummaryState>,
}
```

**Description:**
Holds the current state and references required to render an artifact pane, including optional access to document progress and summary data.

**Parameters:**
- `artifact` — The mutable reference to the artifact being drawn, or None if no artifact is active.
- `focused` — Indicates whether this pane currently has input focus.
- `doc_progress` — Optional reference to the current document loading/processing state.
- `doc_summary` — Optional reference to metadata summarizing the document content.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_terminal](draw_terminal.md)
- [draw_host_input](draw_host_input.md)
- [draw_tool_pane](draw_tool_pane.md)
- [draw_input](draw_input.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
