## extract_diagnostics_surfaces_failed_cargo_tests

**Syntax:**
```rs
fn extract_diagnostics_surfaces_failed_cargo_tests()
```

**Description:**
Verifies that the `extract_diagnostics` utility correctly parses and surfaces failure details from `cargo test` output, including failed test names, panic stack traces, and overall test failure status.

**Example:**
```rs
let output = r#"
running 2 tests
test example::passes ... ok
test example::fails ... FAILED

failures:

---- example::fails stdout ----
thread 'example::fails' panicked at src/example.rs:42:9:
assertion failed: left == right

test result: FAILED. 1 passed; 1 failed; 0 ignored
error: test failed, to rerun pass `--bin omen`
"#;

let diagnostics = extract_diagnostics(output, false);
assert!(diagnostics.contains("test example::fails ... FAILED"));
assert!(diagnostics.contains("thread 'example::fails' panicked"));
assert!(diagnostics.contains("error: test failed"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [hash](hash.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [git_init_repo](git_init_repo.md)
- [insert_plan](insert_plan.md)
- [selfmod_apply_git_worktree_applies_on_success_and_cleans_up](selfmod_apply_git_worktree_applies_on_success_and_cleans_up.md)
- [selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo](selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
<!-- OMEN:SEE_ALSO:END -->
