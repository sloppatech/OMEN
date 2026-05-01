# Module: `src/llm/openai_compat_tests`

## Purpose
Validates `OpenAiCompatClient` URL construction logic for various host formats (bare host, IPv6, full URLs) and provides a pre-configured testing environment via `LlmConfig`.

## Architecture
The module relies on `crate::config` to supply test configurations (`cfg`) and interacts with `crate::llm` types to instantiate and verify the `OpenAiCompatClient`. It operates as a test suite ensuring URL normalization rules (scheme addition, port preservation) behave correctly across inputs.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`base_url_adds_scheme_and_port_for_bare_host`](base_url/base_url_adds_scheme_and_port_for_bare_host.md) | `fn` | Verifies that the `OpenAiCompatClient` constructor correctly appends the default HTTP scheme and explicit port to a bare host configuration. Ensures the resulting `base_url` string matches the expected format `"http://localhost:1234"`. |
| [`base_url_preserves_bracketed_ipv6_with_port_without_scheme`](base_url/base_url_preserves_bracketed_ipv6_with_port_without_scheme.md) | `fn` | This test verifies that when constructing an `OpenAiCompatClient` with a bracketed IPv6 address and port without a scheme, the resulting `base_url()` correctly defaults to "http://" while preserving the original IPv6 format. |
| [`base_url_preserves_full_url`](base_url/base_url_preserves_full_url.md) | `fn` | Verifies that the `OpenAiCompatClient` correctly preserves the full URL provided during initialization via the `cfg` constructor. The test confirms that retrieving the base URL returns the exact string passed to the client without modification or truncation. |
| [`base_url_preserves_host_port_without_scheme`](base_url/base_url_preserves_host_port_without_scheme.md) | `fn` | This test verifies that the `OpenAiCompatClient` correctly constructs a base URL by combining the provided host and port without including an explicit scheme in the input. It ensures the resulting URL defaults to "http://" when only host and port are supplied. |
| [`cfg`](base_url/cfg.md) | `fn` | Creates and returns a pre-configured `LlmConfig` instance tailored for local testing scenarios. It sets default values such as the "test" model name, temperature of 0.7, and enables context summarization with KV cache offloading. |

## Dependencies
- `crate::config`
- `crate::llm`


## Entry Points
- `base_url_adds_scheme_and_port_for_bare_host`: Verifies default scheme/port appending for bare hosts. - `base_url_preserves_bracketed_ipv6_with_port_without_scheme`: Validates IPv6 format handling without schemes. - `base_url_preserves_full_url`: Ensures existing full URLs remain unmodified. - `base_url_preserves_host_port_without_scheme`: Confirms correct construction from host/port pairs only. - `cfg`: Factory function returning a pre-configured `LlmConfig` for local testing.
