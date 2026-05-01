## new

**Syntax:**
```rs
pub fn new(title: String, language: String, content: &str) -> Self;
```

**Description:**
Creates a new instance of the artifact type with the specified title and programming language. It initializes the internal editor buffer using the provided text content and sets the file path to `None`.

**Parameters:**
- `title` — The display title for the artifact.
- `language` — The programming or markup language identifier associated with the content.
- `content` — The initial text content to populate the editor buffer.

**Returns:**
A new instance of the type containing the initialized fields.

**Example:**
```rs
let artifact = Artifact::new(
    "My Script".to_string(),
    "python".to_string(),
    "print('Hello, World!')"
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [content](content.md)
- [Artifact](Artifact.md)
<!-- OMEN:SEE_ALSO:END -->
