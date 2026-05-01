## prune_broken_see_also_links

**Syntax:**
```rs
pub(super) fn prune_broken_see_also_links(doc_root: &std::path::Path) -> usize
```

**Description:**
Scans Markdown files within a specified directory for "See also" blocks and removes any links that point to non-existent file paths.

**Parameters:**
- `doc_root` — The root directory path where the documentation scan begins.

**Returns:**
The total number of files that were modified during the pruning process.

**Example:**
```rs
let doc_path = std::path::Path::new("./docs");
let modified_count = prune_broken_see_also_links(doc_path);
println!("Cleaned up {} files.", modified_count);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [upsert_see_also_block](upsert_see_also_block.md)
- [parse_md_link_entry](parse_md_link_entry.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
<!-- OMEN:SEE_ALSO:END -->
