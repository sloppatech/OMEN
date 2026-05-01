## normalize_absolute_path

**Syntax:**
```rs
fn normalize_absolute_path(path: &Path) -> Result<PathBuf>
```

**Description:**
Reconstructs an absolute path by iterating through its components, discarding current directory markers, and collapsing parent directory references. Returns an error if traversing parent directories would escape the filesystem root.

**Parameters:**
- `path` — The absolute path to normalize.

**Returns:**
A `PathBuf` containing the cleaned absolute path, or an error if the path attempts to traverse above the root.

**Example:**
```rs
let normalized = normalize_absolute_path(Path::new("/usr/../local/bin/./rustc"))?;
// normalized is "/usr/local/bin/rustc"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [FileViewMode](FileViewMode.md)
- [parse_file_view_mode](parse_file_view_mode.md)
- [generate_file_map](generate_file_map.md)
- [extract_structural_symbols](extract_structural_symbols.md)
- [extract_rust_symbol](extract_rust_symbol.md)
<!-- OMEN:SEE_ALSO:END -->
