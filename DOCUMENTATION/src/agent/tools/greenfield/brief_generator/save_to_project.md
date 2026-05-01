## save_to_project

**Syntax:**
```rs
pub fn save_to_project(&self, brief: &Brief, project_root: PathBuf) -> Result<(), String>
```

**Description:**
Persists a `Brief` instance to the project's `.omen/brief.yaml` file. The method automatically creates the `.omen` directory if it does not already exist.

**Parameters:**
- `brief` — The brief data structure to be serialized and saved.
- `project_root` — The filesystem path to the root of the project.

**Returns:**
An empty `Result` indicating success, or a `String` containing the error message if directory creation or file writing fails.

**Example:**
```rs
let project_path = PathBuf::from("/home/user/my_project");
let brief = Brief::new(/* ... */);

generator.save_to_project(&brief, project_path)
    .expect("Failed to save brief to project");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [BriefGenerator](BriefGenerator.md)
- [generate](generate.md)
<!-- OMEN:SEE_ALSO:END -->
