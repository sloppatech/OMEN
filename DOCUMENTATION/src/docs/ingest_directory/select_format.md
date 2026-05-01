## select_format

**Syntax:**
```rs
fn select_format(opts: &IngestDirectoryOptions, path: &Path) -> IngestFormat
```

**Description:**
Determines the appropriate `IngestFormat` for a given file path based on user options or automatic extension detection. If the format is explicitly set to something other than Auto in the options, that value is returned; otherwise, it infers the format from the file extension.

**Parameters:**
- `opts` — Reference to `IngestDirectoryOptions` containing the configured format settings.
- `path` — Reference to the file path used for extension detection.

**Returns:**
The selected `IngestFormat` (Html, Markdown, or Text). Defaults to Text if no specific match is found or the extension is missing.

**Example:**
```rs
// Returns IngestFormat::Html regardless of extension because format is set
let format = select_format(&opts { format: IngestFormat::Html }, &path);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestFormat](IngestFormat.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestReport](IngestReport.md)
<!-- OMEN:SEE_ALSO:END -->
