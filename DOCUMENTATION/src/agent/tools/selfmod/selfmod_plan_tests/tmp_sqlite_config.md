## tmp_sqlite_config

**Syntax:**
```rs
fn tmp_sqlite_config(db_path: &std::path::Path) -> Config
```

**Description:**
Creates and returns a new `Config` instance configured to use SQLite as the storage backend, with the database path set to the provided argument. This helper function is primarily used for testing purposes within the self-modification plan test suite.

**Parameters:**
- `db_path` — A reference to the file system path where the SQLite database file should be located or created.

**Returns:**
A fully initialized `Config` struct with `storage.backend` set to `Sqlite` and `storage.sqlite.path` populated with the string representation of `db_path`.

**Example:**
```rs
// Initialize a test config pointing to /tmp/test.db
let path = std::path::Path::new("/tmp/test.db");
let cfg = tmp_sqlite_config(path);
assert_eq!(cfg.storage.backend, StorageBackend::Sqlite);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [selfmod_plan_creates_plan_record](selfmod_plan_creates_plan_record.md)
- [apply_unified_diff_tolerates_whitespace_in_context_and_deletions](apply_unified_diff_tolerates_whitespace_in_context_and_deletions.md)
- [apply_unified_diff_tolerates_offset](apply_unified_diff_tolerates_offset.md)
- [selfmod_plan_accepts_unified_diff_instead_of_full_content](selfmod_plan_accepts_unified_diff_instead_of_full_content.md)
- [selfmod_plan_prefers_unified_diff_over_new_content_when_both_present](selfmod_plan_prefers_unified_diff_over_new_content_when_both_present.md)
- [selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present](selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present.md)
- [selfmod_plan_rejects_noop_change](selfmod_plan_rejects_noop_change.md)
<!-- OMEN:SEE_ALSO:END -->
