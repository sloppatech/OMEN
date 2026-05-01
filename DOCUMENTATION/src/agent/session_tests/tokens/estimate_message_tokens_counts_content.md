## estimate_message_tokens_counts_content

**Syntax:**
```rs
fn estimate_message_tokens_counts_content()
```

**Description:**
This test function verifies that the `Session::estimate_message_tokens` method correctly calculates a token count greater than 8 for a standard user message containing "hello world". It constructs a sample `Message` and asserts the estimation result.

**Parameters:**
None (Unit Test Function)

**Returns:**
None (Test Assertion only)

**Example:**
```rs
// Run this test to validate token estimation logic
fn main() {
    // In a real scenario, this would be part of #[test]
    estimate_message_tokens_counts_content(); 
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_tokens_is_reasonable](estimate_tokens_is_reasonable.md)
<!-- OMEN:SEE_ALSO:END -->
