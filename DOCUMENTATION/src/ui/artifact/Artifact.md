## Artifact

**Syntax:**
```rs
pub struct Artifact {
    pub title: String,
    pub language: String,
    pub buffer: crate::editor_core::EditorBuffer,
    pub path: Option<PathBuf>,
}
```

**Description:**
Represents an editor artifact containing its metadata and associated content buffer. The `path` field tracks the source file location to enable saving operations.

**Parameters:**
- `title` — The display name of the artifact.
- `language` — The programming language identifier for syntax highlighting and context.
- `buffer` — The underlying editor state managing text content.
- `path` — Optional file system path if opened from disk; used for Ctrl+S save operations.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [content](content.md)
<!-- OMEN:SEE_ALSO:END -->
