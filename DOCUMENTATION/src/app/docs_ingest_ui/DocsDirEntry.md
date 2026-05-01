## DocsDirEntry

**Syntax:**
```rs
pub(crate) enum DocsDirEntry {
    UseThisFolder,
    ParentFolder { path: PathBuf },
    Subdir { name: String, path: PathBuf },
}
```

**Description:**
Represents a selectable entry in the documentation directory tree for ingestion. It distinguishes between the current folder, its parent, and specific subdirectories with their paths.

**Parameters:**
- `ParentFolder` — Variant containing the parent directory path (`PathBuf`).
- `Subdir` — Variant containing the subdirectory name (`String`) and its full path (`PathBuf`).

**Example:**
```rs
let entry = DocsDirEntry::Subdir { 
    name: String::from("manual"), 
    path: PathBuf::from("/docs/manual") 
};
match entry {
    DocsDirEntry::UseThisFolder => println!("Using current folder"),
    DocsDirEntry::ParentFolder { path } => println!("Parent is {}", path.display()),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestField](DocsIngestField.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
