## sanitize_surrogates

**Syntax:**
```rs
pub fn sanitize_surrogates(text: &str) -> String
```

**Description:**
Replaces all Unicode surrogate code points (values between 0xD800 and 0xDFFF) within the input string with the replacement character (\u{FFFD}). This ensures the resulting string contains only valid, non-surrogate Unicode characters.

**Parameters:**
- `text` — The input string slice containing potential invalid surrogate sequences.

**Returns:**
A new `String` where all isolated surrogates have been replaced by the replacement character.

**Example:**
```rs
// Replaces a standalone high surrogate (0xD800) with �
let cleaned = sanitize_surrogates("Hello\u{D800}World"); 
// Result: "Hello�World"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_injection_patterns](get_injection_patterns.md)
- [scan_for_injection](scan_for_injection.md)
<!-- OMEN:SEE_ALSO:END -->
