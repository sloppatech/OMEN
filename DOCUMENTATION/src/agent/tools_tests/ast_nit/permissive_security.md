## permissive_security

**Syntax:**
```rs
fn permissive_security() -> SecurityConfig;
```

**Description:**
Creates a default security configuration with working directory restrictions disabled, intended for testing scenarios requiring unrestricted access.

**Returns:**
A `SecurityConfig` instance where `restrict_to_cwd` is set to false.

**Example:**
```rs
let config = permissive_security();
// Configure test environment without filesystem isolation
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ast_nit_serialize_can_scope_to_symbol](ast_nit_serialize_can_scope_to_symbol.md)
<!-- OMEN:SEE_ALSO:END -->
