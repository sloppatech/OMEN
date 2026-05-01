## load_snippets

**Syntax:**
```rs
fn load_snippets(dir: &Path) -> Vec<Snippet>
```

**Description:**
Reads YAML files from the specified directory, parses them into `Snippet` objects based on their manifest, and returns a sorted list of valid snippets. It gracefully handles missing directories or unreadable files by skipping errors.

**Parameters:**
- `dir` — A reference to the directory path (`&Path`) containing the snippet definition files.

**Returns:**
A `Vec<Snippet>` containing all successfully parsed snippets, sorted alphabetically by name. If the directory cannot be read or contains no valid YAML files, an empty vector is returned.

**Example:**
```rs
let snippets = load_snippets(&Path::new("./src/snippets"))?;
// snippets now holds a sorted list of valid Snippet objects
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [new](new.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [App](App.md)
- [save_config](save_config.md)
- [set_mcp_manager](set_mcp_manager.md)
<!-- OMEN:SEE_ALSO:END -->
