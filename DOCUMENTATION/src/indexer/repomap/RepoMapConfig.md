## RepoMapConfig

**Syntax:**
```rs
pub struct RepoMapConfig {
    pub max_tokens: usize,
    pub map_mul_no_files: usize,
    pub max_context_window: usize,
}
```

**Description:**
Defines configuration settings for repository mapping operations. Controls token limits and context window constraints used during the indexing process.

**Example:**
```rs
let config = RepoMapConfig { 
    max_tokens: 4096, 
    map_mul_no_files: 2, 
    max_context_window: 16384 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [new](new.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
- [build_references](build_references.md)
<!-- OMEN:SEE_ALSO:END -->
