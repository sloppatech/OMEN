## get_injection_patterns

**Syntax:**
```rs
fn get_injection_patterns() -> &'static Vec<(&'static str, Regex)>
```

**Description:**
Retrieves a cached vector of named regex patterns used to detect common prompt injection and data exfiltration attempts. The function uses lazy initialization to ensure the pattern definitions are constructed only once at runtime.

**Parameters:**
None

**Returns:**
A static reference to a `Vec` containing tuples, where each tuple consists of a pattern name (e.g., `"system_prompt"`) and its corresponding compiled `Regex`.

**Example:**
```rs
let patterns = get_injection_patterns();
// Iterate over patterns to check input against known injection signatures
for (name, regex) in patterns.iter() {
    if regex.is_match(input_text) {
        println!("Detected potential '{}' attack.", name);
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [scan_for_injection](scan_for_injection.md)
- [sanitize_surrogates](sanitize_surrogates.md)
<!-- OMEN:SEE_ALSO:END -->
