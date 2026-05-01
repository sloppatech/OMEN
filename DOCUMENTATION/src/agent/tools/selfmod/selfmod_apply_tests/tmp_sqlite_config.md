## tmp_sqlite_config

**Syntax:**
```rs
fn tmp_sqlite_config(db_path: &std::path::Path) -> Config
```

**Description:**
Creates and returns a `Config` instance configured to use SQLite as the storage backend. It sets the database path from the provided argument within the configuration structure.

**Parameters:**
- `db_path` — A reference to a file system path indicating where the SQLite database file should be located.

**Returns:**
A fully initialized `Config` object with the storage backend set to `Sqlite` and the specific database path assigned.

**Example:**
```rs
// Usage example in Rust context (not Delphi)
let config = tmp_sqlite_config(&Path::new("/tmp/test.db"));
assert_eq!(config.storage.backend, StorageBackend::Sqlite);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [hash](hash.md)
- [git_init_repo](git_init_repo.md)
- [insert_plan](insert_plan.md)
- [selfmod_apply_git_worktree_applies_on_success_and_cleans_up](selfmod_apply_git_worktree_applies_on_success_and_cleans_up.md)
- [selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo](selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
- [selfmod_apply_marks_applied_on_success](selfmod_apply_marks_applied_on_success.md)
<!-- OMEN:SEE_ALSO:END -->
