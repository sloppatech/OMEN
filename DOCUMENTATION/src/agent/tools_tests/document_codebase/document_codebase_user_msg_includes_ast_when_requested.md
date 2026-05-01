## document_codebase_user_msg_includes_ast_when_requested

**Syntax:**
```rs
fn document_codebase_user_msg_includes_ast_when_requested()
```

**Description:**
Verifies that the `build_document_user_msg` function correctly includes AST representation markers when an AST payload is provided. It asserts the presence of both code block (` ```rs`) and AST block (` ```ast-nit`) delimiters in the generated message string.

**Parameters:**
None (Unit test function).

**Example:**
```rs
// Minimal usage within a test suite
fn document_codebase_user_msg_includes_ast_when_requested() {
    // Test execution logic ensures msg.contains("```ast-nit") returns true
}
```
