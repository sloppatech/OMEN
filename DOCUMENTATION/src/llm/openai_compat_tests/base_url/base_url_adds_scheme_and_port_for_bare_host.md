## base_url_adds_scheme_and_port_for_bare_host

**Syntax:**
```rs
fn base_url_adds_scheme_and_port_for_bare_host()
```

**Description:**
Verifies that the `OpenAiCompatClient` constructor correctly appends the default HTTP scheme and explicit port to a bare host configuration. Ensures the resulting `base_url` string matches the expected format `"http://localhost:1234"`.

**Parameters:**
None (Unit test function).

**Returns:**
None (Assertion-based verification).

**Example:**
```rs
fn base_url_adds_scheme_and_port_for_bare_host() {
    let client = OpenAiCompatClient::new(cfg("localhost", 1234));
    assert_eq!(client.base_url(), "http://localhost:1234");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cfg](cfg.md)
- [base_url_preserves_full_url](base_url_preserves_full_url.md)
- [base_url_preserves_host_port_without_scheme](base_url_preserves_host_port_without_scheme.md)
- [base_url_preserves_bracketed_ipv6_with_port_without_scheme](base_url_preserves_bracketed_ipv6_with_port_without_scheme.md)
<!-- OMEN:SEE_ALSO:END -->
