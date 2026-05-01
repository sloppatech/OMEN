## permissive_security

**Syntax:**
```rs
fn permissive_security() -> SecurityConfig;
```

**Description:**
Creates a test-specific security configuration that disables restrictions on the current working directory.

**Returns:**
A `SecurityConfig` instance with `restrict_to_cwd` set to false, allowing broader file system access for testing purposes.

**Example:**
```rs
let config = permissive_security();
// Use config in tests where cwd restrictions are not required
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [scp_list_prefers_db_inventory_when_present](scp_list_prefers_db_inventory_when_present.md)
- [context_explain_prefers_db_last_scp_when_present](context_explain_prefers_db_last_scp_when_present.md)
<!-- OMEN:SEE_ALSO:END -->
