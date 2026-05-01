## permissive_security

**Syntax:**
```rs
fn permissive_security() -> SecurityConfig;
```

**Description:**
Constructs a test-oriented security configuration that disables current working directory restrictions.

**Returns:**
A `SecurityConfig` instance where file system access is not limited to the initial execution path.

**Example:**
```rs
let config = permissive_security();
// Use in SCP tool tests requiring unrestricted file paths
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [scp_build_is_deterministic_over_file_order_and_paths](scp_build_is_deterministic_over_file_order_and_paths.md)
<!-- OMEN:SEE_ALSO:END -->
