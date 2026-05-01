## atomic_write

**Syntax:**
```rs
fn atomic_write(path: &std::path::Path, content: &str) -> anyhow::Result<()>
```

**Description:**
Atomically writes string content to a file by first writing to a temporary file and then renaming it. This ensures that the target file is either left intact or contains the complete new content, avoiding corruption from partial writes or power failures. It also creates any necessary parent directories before writing.

**Parameters:**
- `path` — The destination path where the content will be written.
- `content` — The string data to write into the destination file.

**Returns:**
An empty result (`Ok(())`) on success, or an error from `anyhow::Result<()>` if directory creation, file writing, syncing, or renaming fails.

**Example:**
```rs
atomic_write("/tmp/config.txt", "setting=value")?;
// Ensures /tmp/config.txt contains "setting=value" atomically.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
