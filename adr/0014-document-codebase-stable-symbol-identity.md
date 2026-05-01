<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0014: Stable Symbol Identity for `document_codebase` Delta Caching

- Status: Implemented (2026-04-17)
- Owners: repo maintainers
- Related:
  - ADR 0003 (Phase 4 Structured Context and AST NIT — original documentation tooling)

## Context

`document_codebase` tracks which symbols have already been documented using a per-file
`.state.json` file containing a `completed` set. The intent is that subsequent runs skip
already-documented symbols and only process new ones (delta mode).

This mechanism is broken in practice. The identity key for each symbol is constructed as:

```rust
fn state_key_for_symbol(name: &str, line: usize) -> String {
    format!("{}_Line_{}", name, line)
}
```

Line number is embedded in the key. Any insertion of code above a symbol — a new function,
an import, a comment block — shifts that symbol's line number. Its new key is absent from
`completed`, so it is treated as undocumented and re-queued for a full LLM pass. On an active
codebase, this happens on nearly every commit, causing `document_codebase` to re-document the
majority of symbols on every invocation rather than only new ones.

Secondary effect: because the key is also the `.md` filename, each line-number shift produces
a new `.md` file while the old one is left on disk as an orphan. The integrity check (lines
632–637 of `document_codebase.rs`) detects these orphans but only reports them — it does not
remove them from `completed` or delete the stale files. The `DOCUMENTATION/` tree therefore
accumulates duplicate stale files over time.

## Decision

Replace the line-number–based key with a **name-only key** scoped to the file:

```rust
fn state_key_for_symbol(name: &str, _line: usize) -> String {
    name.to_string()
}
```

Line number is retained as metadata for display and link generation only, not as part of
identity. The `.md` filename and `completed` entries become `{name}.md` /
`"FunctionName"` respectively.

### Collision handling

If two symbols in the same file share a name (e.g. two `new` impl methods on different
structs), a suffix is appended at indexing time: `new`, `new_2`, `new_3`, etc., ordered by
line number. This preserves uniqueness within a file without embedding a volatile line number.

### Migration

On first run after this change, existing `completed` entries using the old
`Name_Line_N` format will not match new `Name` keys, causing a one-time full re-documentation
pass per file. This is acceptable and expected. Old `Name_Line_N.md` files should be cleaned
up by a migration helper or manually; they will not be regenerated.

### Orphan cleanup

The integrity check should be extended to also **remove** broken entries from `completed` and
**delete** the corresponding stale `.md` files rather than only reporting them. This prevents
accumulation of stale artifacts going forward.

## Consequences

- Delta caching works correctly: symbols that have not changed survive across commits that
  insert or remove unrelated code elsewhere in the file.
- `DOCUMENTATION/` no longer accumulates stale `.md` files after line-number shifts.
- One-time full re-documentation pass required after the migration.
- Symbol identity is now name-scoped-to-file, which is stable for the common case. Symbols
  that are genuinely renamed still require re-documentation (correct behavior).
- Two symbols with the same name in one file receive a deterministic numeric suffix. This is
  rare in Rust (trait impls aside) and the suffix is stable as long as relative ordering
  does not change.

## Files affected

- `src/agent/tools/docs/document_codebase.rs` — `state_key_for_symbol`, integrity check,
  collision-suffix logic at symbol discovery time
