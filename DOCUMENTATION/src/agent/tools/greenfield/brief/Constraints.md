## Constraints

**Syntax:**
```rs
pub struct Constraints {
    pub language_preference: Option<String>,
    pub must_use: Vec<String>,
    pub must_avoid: Vec<String>,
}
```

**Description:**
Defines a set of rules and preferences used to guide the generation process by specifying mandatory elements, prohibited content, and linguistic preferences.

**Parameters:**
- `language_preference` — An optional string indicating the preferred language for the output.
- `must_use` — A list of strings representing mandatory terms or elements that must be included.
- `must_avoid` — A list of strings representing prohibited terms or elements that must be excluded.

**Example:**
```rs
let constraints = Constraints {
    language_preference: Some("English".to_string()),
    must_use: vec!["performance".to_string(), "safety".to_string()],
    must_avoid: vec!["deprecated".to_string()],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Brief](Brief.md)
- [TargetPlatform](TargetPlatform.md)
- [PrimaryUse](PrimaryUse.md)
- [PerformanceRequirement](PerformanceRequirement.md)
- [save_to_file](save_to_file.md)
- [load_from_file](load_from_file.md)
<!-- OMEN:SEE_ALSO:END -->
