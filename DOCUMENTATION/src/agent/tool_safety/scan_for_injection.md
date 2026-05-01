## scan_for_injection

**Syntax:**
```rs
pub fn scan_for_injection(text: &str) -> Option<String>
```

**Description:**
Scans the provided text against known injection patterns to detect potential prompt injection attacks. Returns a warning message if a match is found, or `None` otherwise.

**Parameters:**
- `text` — The string input to be analyzed for suspicious content.

**Returns:**
An optional `String` containing a formatted warning message and the name of the detected pattern if an injection attempt is identified; returns `None` if no patterns match.

**Example:**
```rs
if let Some(warning) = scan_for_injection(user_input) {
    println!("{}", warning);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_injection_patterns](get_injection_patterns.md)
- [sanitize_surrogates](sanitize_surrogates.md)
<!-- OMEN:SEE_ALSO:END -->
