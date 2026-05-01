## base_url_preserves_bracketed_ipv6_with_port_without_scheme

**Syntax:**
```rs
fn base_url_preserves_bracketed_ipv6_with_port_without_scheme()
```

**Description:**
This test verifies that when constructing an `OpenAiCompatClient` with a bracketed IPv6 address and port without a scheme, the resulting `base_url()` correctly defaults to "http://" while preserving the original IPv6 format.

**Parameters:**
None

**Returns:**
N/A (Test function)

**Example:**
```rs
fn test_ipv6_port() {
    let client = OpenAiCompatClient::new(cfg("[::1]:1234", 9999));
    assert_eq!(client.base_url(), "http://[::1]:1234");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [base_url_adds_scheme_and_port_for_bare_host](base_url_adds_scheme_and_port_for_bare_host.md)
- [base_url_preserves_full_url](base_url_preserves_full_url.md)
- [base_url_preserves_host_port_without_scheme](base_url_preserves_host_port_without_scheme.md)
<!-- OMEN:SEE_ALSO:END -->
