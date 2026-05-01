## is_module_summary_path

**Syntax:**
```rs
fn is_module_summary_path(path: &Path) -> bool;
```

**Description:**
Checks if the file name of a given `Path` corresponds to a module or crate summary documentation file. It returns true only for files named `_module_summary.md` or `_crate_summary.md`.

**Parameters:**
- `path` — A reference to a `std::path::Path` representing the file path to check.

**Returns:**
`true` if the file name matches one of the summary patterns, `false` otherwise.

**Example:**
```rs
let module_path = Path::new("docs/_module_summary.md");
let crate_path = Path::new("docs/_crate_summary.md");
let other_path = Path::new("docs/README.md");

assert!(is_module_summary_path(module_path));
assert!(is_module_summary_path(crate_path));
assert!(!is_module_summary_path(other_path));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [IngestCorpus](IngestCorpus.md)
- [from_str](from_str_3.md)
- [default_krate](default_krate.md)
<!-- OMEN:SEE_ALSO:END -->
