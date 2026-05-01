## load_from_file

**Syntax:**
```rs
pub fn load_from_file(path: PathBuf) -> std::io::Result<Self>
```

**Description:**
Loads and deserializes a `Brief` instance from a YAML file located at the specified path.

**Parameters:**
- `path` — The filesystem path to the target YAML file.

**Returns:**
A `std::io::Result` containing the deserialized `Self` instance or an error if the file cannot be read or parsed.

**Example:**
```rs
let brief = Brief::load_from_file(PathBuf::from("config/brief.yaml"))?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Brief](Brief.md)
- [TargetPlatform](TargetPlatform.md)
- [PrimaryUse](PrimaryUse.md)
- [PerformanceRequirement](PerformanceRequirement.md)
- [Constraints](Constraints.md)
- [save_to_file](save_to_file.md)
<!-- OMEN:SEE_ALSO:END -->
