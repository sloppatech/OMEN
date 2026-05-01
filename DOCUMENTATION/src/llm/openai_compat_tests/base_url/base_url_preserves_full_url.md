## base_url_preserves_full_url

**Syntax:**
```rs
fn base_url_preserves_full_url()
```

**Description:**
Verifies that the `OpenAiCompatClient` correctly preserves the full URL provided during initialization via the `cfg` constructor. The test confirms that retrieving the base URL returns the exact string passed to the client without modification or truncation.

**Parameters:**
None

**Returns:**
N/A (This is a unit test function).

**Example:**
```rs
// Unit test demonstrating full URL preservation
fn test_base_url_preserves_full_url() {
    let client = OpenAiCompatClient::new(cfg("http://127.0.0.1:1234", 9999));
    assert_eq!(client.base_url(), "http://127.0.0.1:1234");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [base_url_adds_scheme_and_port_for_bare_host](base_url_adds_scheme_and_port_for_bare_host.md)
- [base_url_preserves_host_port_without_scheme](base_url_preserves_host_port_without_scheme.md)
- [base_url_preserves_bracketed_ipv6_with_port_without_scheme](base_url_preserves_bracketed_ipv6_with_port_without_scheme.md)
<!-- OMEN:SEE_ALSO:END -->
