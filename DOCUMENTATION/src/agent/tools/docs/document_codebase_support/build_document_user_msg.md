## build_document_user_msg

**Syntax:**
```rs
fn build_document_user_msg(
    representation: CodeRepresentation,
    tag_kind: &str,
    tag_name: &str,
    relative_display: &str,
    start_line: usize,
    end_line: usize,
    ext: &str,
    snippet: &str,
    snippet_ast_nit: Option<(String, crate::indexer::AstNitStats)>,
) -> String;
```

**Description:**
Constructs a formatted message for documentation tasks by combining code snippets with optional AST analysis metadata. It adapts the output format based on the specified `CodeRepresentation` variant.

**Parameters:**
- `representation` — Determines content structure (raw code, AST stats only, or hybrid).
- `tag_kind` — Classification type of the symbol being documented.
- `tag_name` — Specific name of the symbol element.
- `relative_display` — Human-readable location path for context.
- `start_line`, `end_line` — Line range within the source file.
- `ext` — File extension used for syntax formatting blocks.
- `snippet` — Source code text content to be processed.
- `snippet_ast_nit` — Optional tuple containing AST string and statistics.

**Returns:**
Formatted string message intended for LLM consumption, including context headers and code/AST blocks.

**Example:**
```rs
let msg = build_document_user_msg(
    CodeRepresentation::Code,
    "function",
    "main",
    "src/main.rs", 10, 25, "rs", "fn main() {}", None
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
