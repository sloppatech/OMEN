## permissive_security

**Syntax:**
```rs
pub fn permissive_security() -> SecurityConfig
```

**Description:**
Creates and returns a `SecurityConfig` instance derived from the default configuration, but with path restrictions disabled. This allows operations outside the current working directory (CWD).

**Parameters:**
None

**Returns:**
A `SecurityConfig` struct where the `restrict_to_cwd` flag is set to `false`.

**Example:**
```rs
let config = permissive_security();
// Use 'config' in a pipeline that requires unrestricted file access
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
<!-- OMEN:SEE_ALSO:END -->
