## Citation

**Syntax:**
```rs
pub struct Citation {
    pub url: String,
    pub title: String,
}
```

**Description:**
Represents a bibliographic reference or source link, containing the web address and a descriptive title of the cited material.

**Example:**
```rs
let citation = Citation {
    url: String::from("https://rust-lang.org"),
    title: String::from("Rust Programming Language"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResearchFindings](ResearchFindings.md)
- [Finding](Finding.md)
<!-- OMEN:SEE_ALSO:END -->
