## graph_index_indexes_rust_files_into_sqlite_graphstore

**Syntax:**
```rs
async fn graph_index_indexes_rust_files_into_sqlite_graphstore()
```

**Description:**
Test function that verifies the GraphIndexTool correctly indexes Rust files into a SQLite-based graph store, including module relationships and intra-file call edges.

**Parameters:**
None (test function)

**Returns:**
N/A (test function with no return value)

**Example:**
```rs
// Execute test to verify indexing behavior
graph_index_indexes_rust_files_into_sqlite_graphstore().await;

// Expected results:
// - File symbols are indexed correctly
// - Module edges connect lib.rs → foo.rs
// - Call edges link symbol a to symbol b within calls.rs
```

**Test Coverage:**
- Verifies file creation and parsing of Rust source files (lib.rs, foo.rs, calls.rs)
- Validates SQLite storage backend configuration
- Asserts symbol indexing for functions (e.g., `a` in lib.rs)
- Confirms module relationship edges (Mod edge between lib.rs and foo.rs)
- Checks intra-file call graph edges within same file (calls.rs: a → b)

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
<!-- OMEN:SEE_ALSO:END -->
