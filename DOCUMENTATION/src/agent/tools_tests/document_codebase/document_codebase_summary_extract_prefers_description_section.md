## document_codebase_summary_extract_prefers_description_section

**Syntax:**
```rs
fn extract_symbol_doc_summary(doc: &str) -> String;
```

**Description:**
Extracts the summary text from a symbol's documentation comment, specifically preferring the content within the **Description** section if present. This function is used to generate concise one-sentence summaries for codebase elements like structs and functions.

**Parameters:**
- `doc` — A string slice containing the full documentation block (Markdown formatted) of the symbol to analyze.

**Returns:**
The extracted summary text, which corresponds to the content found under the **Description** header or the first available summary paragraph in the documentation string.

**Example:**
```rs
// Input doc string:
let input = r#"## GraphStore
**Description:** Primary graph handle for file, symbol, and edge persistence."#;

// Function call result:
let summary = extract_symbol_doc_summary(input);
// Returns: "Primary graph handle for file, symbol, and edge persistence."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [document_codebase_user_msg_includes_ast_when_requested](document_codebase_user_msg_includes_ast_when_requested.md)
- [document_codebase_summary_extracts_rust_dependencies](document_codebase_summary_extracts_rust_dependencies.md)
- [document_codebase_renders_module_components_with_relative_links](document_codebase_renders_module_components_with_relative_links.md)
<!-- OMEN:SEE_ALSO:END -->
