## generate_baseline_test

**Syntax:**
```rs
async fn generate_baseline_test(project_path: &Path, stack_name: &str) -> Result<(), String>
```

**Description:**
Creates a default integration test file in the project's test directory if the provided stack name indicates a Rust project.

**Parameters:**
- `project_path` — The filesystem path to the root of the target project.
- `stack_name` — A string slice used to identify the technology stack; triggers generation if it contains "Rust".

**Returns:**
An empty `Result` on success, or a `String` containing the error message if directory creation or file writing fails.

**Example:**
```rs
let project_dir = Path::new("/tmp/new_project");
generate_baseline_test(project_dir, "Rust").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScaffoldGenerator](ScaffoldGenerator.md)
- [generate](generate.md)
- [run_command](run_command.md)
<!-- OMEN:SEE_ALSO:END -->
