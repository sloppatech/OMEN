## check_rust_brace_balance

**Syntax:**
```rs
fn check_rust_brace_balance(text: &str) -> anyhow::Result<()>
```

**Description:**
Scans the provided Rust source text to verify that all `{` and `}` characters are properly matched, while correctly ignoring braces that appear inside comments, string literals, character literals, and raw string literals.

**Parameters:**
- `text` — The Rust source code string to validate for brace balance.

**Returns:**
Returns `Ok(())` if all braces are balanced. Returns an `Err` containing a descriptive message and line/column information if an imbalance is detected or if the final brace depth is not zero.

**Example:**
```rs
let code = "fn main() { let x = 1; }";
check_rust_brace_balance(code)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Mode](Mode.md)
<!-- OMEN:SEE_ALSO:END -->
