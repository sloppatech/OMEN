## open_artifact_file

**Syntax:**
```rs
pub(super) fn open_artifact_file(&mut self, path_str: &str, title_hint: &str);
```

**Description:**
Opens a file specified by `path_str` as an artifact in the UI, handling relative paths and setting appropriate language modes. If successful, it activates the artifact pane; if failed, it logs the error message.

**Parameters:**
- `path_str` — The path to the file (relative or absolute). Relative paths are resolved against the repository root.
- `title_hint` — An optional custom title for the artifact; defaults to the filename if empty.

**Returns:**
This function returns nothing (`void`).

**Example:**
```rs
// Open a markdown file from the repo root as an artifact with a custom title
app.open_artifact_file("README.md", "Project Overview");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ui_set_focus](ui_set_focus.md)
- [ui_set_pane_visible](ui_set_pane_visible.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
<!-- OMEN:SEE_ALSO:END -->
