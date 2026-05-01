## default_krate

**Syntax:**
```rs
pub fn default_krate(&self) -> Option<&'static str>
```

**Description:**
Returns the static string identifier for the current crate variant, or `None` if the variant is `Default`. This function is used to distinguish between module summary configurations.

**Parameters:**
- `&self` — A reference to an instance of the enumeration type containing the method.

**Returns:**
An optional static string slice (`Option<&'static str>`). Returns `None` for the `Self::Default` variant and `"module_summaries"` for the `Self::ModuleSummaries` variant.

**Example:**
```rs
// Assuming 'config' is an instance of the type:
match config.default_krate() {
    Some(name) => println!("Crate name: {}", name),
    None => println!("Using default configuration"),
}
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
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
<!-- OMEN:SEE_ALSO:END -->
