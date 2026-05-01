## ModuleSymbolDoc

**Syntax:**  
```rs
struct ModuleSymbolDoc {
    name: String,
    kind: String,
    summary: String,
    doc_path: std::path::PathBuf,
}
```

**Description:**  
Holds documentation metadata for a module symbol, including its identifier, classification, concise description, and associated file path.

**Example:**  
```rs
let doc = ModuleSymbolDoc {
    name: String::from("calculate_sum"),
    kind: String::from("function"),
    summary: String::from("Adds two integers"),
    doc_path: std::path::PathBuf::from("/docs/math_utils.rs"),
};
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
