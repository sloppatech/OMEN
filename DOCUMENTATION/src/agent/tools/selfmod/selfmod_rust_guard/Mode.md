## Mode
**Syntax:**
```rs
enum Mode {
    Code,
    LineComment,
    BlockComment { depth: usize },
    String,
    Char,
    RawString { hashes: usize },
}
```
**Description:**
Represents the current parsing state of a Rust source file during lexical analysis. It tracks whether the scanner is processing normal code, comments, strings, or character literals.
**Example:**
```rs
let current_mode = Mode::Code;
if current_mode == Mode::LineComment {
    // handle comment content
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_rust_brace_balance](check_rust_brace_balance.md)
<!-- OMEN:SEE_ALSO:END -->
