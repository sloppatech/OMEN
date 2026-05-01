## new

**Syntax:**
```rs
pub async fn new(
    config: Config, 
    config_path: PathBuf, 
    themes_dir: PathBuf, 
    storage: Arc<dyn Storage>, 
    archon: Arc<ArchonManager>
) -> Result<Self>
```

**Description:**
Asynchronously constructs a new `App` instance by initializing core subsystems such as the theme manager, clipboard, vector database, and snippet loaders. It also establishes the initial session state, restores chat history from legacy storage if necessary, configures UI layouts, and loads documentation summaries before returning the fully initialized application object.

**Parameters:**
- `config` — The current application configuration containing settings for LLMs, security, snippets, and UI behavior.
- `config_path` — The file system path where the configuration file is located or should be saved.
- `themes_dir` — The directory path containing available theme definitions for the user interface.
- `storage` — An asynchronous storage backend implementation used for managing sessions and messages.
- `archon` — A shared manager instance responsible for handling global state, command buses, and session planning logic.

**Returns:**
A `Result<Self>` containing the initialized application instance on success, or an error if initialization (e.g., session creation or configuration loading) fails.

**Example:**
```rs
// Minimal usage pattern within a main async entry point
let app = App::new(config, config_path, themes_dir, storage, archon).await?;
app.run().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_snippets](load_snippets.md)
- [publish_event](publish_event.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
<!-- OMEN:SEE_ALSO:END -->
