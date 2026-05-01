## dispatch_command

**Syntax:**
```rs
pub async fn dispatch_command(&self, command: AgentCommand) -> Result<(), DomainError>
```

**Description:**
Asynchronously delegates the provided `AgentCommand` to the internal Archon dispatcher for execution. It wraps the underlying operation in a result type indicating success or failure.

**Parameters:**
- `command` — The `AgentCommand` instance representing the action to be dispatched.

**Returns:**
- `Result<(), DomainError>` — Returns `Ok(())` on successful dispatch, or an error describing any failures encountered during the operation.

**Example:**
```rs
let command = AgentCommand::StartTask;
app.dispatch_command(command).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
