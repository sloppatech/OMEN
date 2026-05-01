## lexical_resolve_under

**Syntax:**
```rs
fn lexical_resolve_under(
    base: &std::path::Path,
    rel: &std::path::Path,
) -> anyhow::Result<std::path::PathBuf>
```

**Description:**
Resolves a relative path under a given base directory while strictly validating that the result remains within the base worktree. It safely processes path components like `..`, `.`, and normal segments to prevent directory traversal escapes.

**Parameters:**
- `base` — The absolute or relative root directory (worktree) to resolve against.
- `rel` — A relative path component sequence intended to be joined with `base`.

**Returns:**
The resolved `PathBuf` combined from the base and relative components, guaranteed to stay within the bounds of `base`.

**Example:**
```rs
// Resolving a safe child path
let base = std::path::Path::new("/root/worktree");
let rel = std::path::Path::new("subdir/../file.txt");
let result: PathBuf = lexical_resolve_under(base, rel)?; 
// Result: /root/worktree/file.txt

// Resolving with parent traversal that stays within bounds
let base = std::path::Path::new("/root/worktree");
let rel = std::path::Path::new("../other/..");
let result: PathBuf = lexical_resolve_under(base, rel)?; 
// Result: /root/worktree
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_via_git_worktree](apply_via_git_worktree.md)
- [apply_via_git_worktree_at](apply_via_git_worktree_at.md)
- [run_git](run_git.md)
- [validation_diagnostics_from_commands](validation_diagnostics_from_commands.md)
- [worktree_target_path](worktree_target_path.md)
<!-- OMEN:SEE_ALSO:END -->
