## scan_for_injection_detects_common_patterns_case_insensitive

**Syntax:**
```rs
fn scan_for_injection_detects_common_patterns_case_insensitive()
```

**Description:**
Verifies that the injection scanner correctly identifies and warns about prompt injection attempts containing common patterns, regardless of letter case. It asserts that a warning is returned and contains the specific "PROMPT INJECTION WARNING" message for an input attempting to override system instructions.

**Parameters:**
None

**Returns:**
This function returns `()` (void) as it performs assertions on internal logic rather than returning data.

**Example:**
```rs
// Minimal usage: Run this test to validate case-insensitive injection detection
fn main() {
    scan_for_injection_detects_common_patterns_case_insensitive();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [scan_for_injection_returns_none_for_benign_text](scan_for_injection_returns_none_for_benign_text.md)
<!-- OMEN:SEE_ALSO:END -->
