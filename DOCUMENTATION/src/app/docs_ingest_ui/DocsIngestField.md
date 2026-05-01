## DocsIngestField

**Syntax:**  
```rs
pub(crate) enum DocsIngestField {
    Root,
    Crate,
}
```

**Description:**  
Specifies which field is being processed during documentation ingestion.

**Example:**  
```rs
let field = DocsIngestField::Root;
match field {
    DocsIngestField::Root => println!("Processing root docs"),
    DocsIngestField::Crate => println!("Processing crate docs"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsDirEntry](DocsDirEntry.md)
- [DocsIngestPickerState](DocsIngestPickerState.md)
- [draw_docs_ingest_overlay](draw_docs_ingest_overlay.md)
- [open_docs_ingest_overlay](open_docs_ingest_overlay.md)
- [refresh_docs_ingest_picker](refresh_docs_ingest_picker.md)
- [clamp_docs_ingest_picker_scroll](clamp_docs_ingest_picker_scroll.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
