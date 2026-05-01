## hash

**Syntax:**
```rs
fn hash(content: &str) -> String
```

**Description:**
Computes the SHA-256 cryptographic hash of the input string and returns it as a lowercase hexadecimal representation.

**Parameters:**
- `content` — The input string slice to be hashed.

**Returns:**
A `String` containing the 64-character hexadecimal digest of the input content.

**Example:**
```rs
let checksum = hash("test data"); 
// Result: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [git_init_repo](git_init_repo.md)
- [insert_plan](insert_plan.md)
- [selfmod_apply_git_worktree_applies_on_success_and_cleans_up](selfmod_apply_git_worktree_applies_on_success_and_cleans_up.md)
- [selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo](selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
- [selfmod_apply_marks_applied_on_success](selfmod_apply_marks_applied_on_success.md)
<!-- OMEN:SEE_ALSO:END -->
