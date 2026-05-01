# Module: `src/agent/tool_safety_tests`

## Purpose
Contains unit tests validating tool safety mechanisms. Verifies that injection scanners detect common patterns case-insensitively and correctly identify benign text as safe without returning detection results.

## Architecture
Implementation resides in `src/agent/tool_safety_tests/injection.rs`. Depends on the parent scope via `super` to access scanning utilities. Assertions check for specific warning messages and null return values under defined input conditions.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`scan_for_injection_detects_common_patterns_case_insensitive`](injection/scan_for_injection_detects_common_patterns_case_insensitive.md) | `fn` | Verifies that the injection scanner correctly identifies and warns about prompt injection attempts containing common patterns, regardless of letter case. It asserts that a warning is returned and contains the specific "PROMPT INJECTION WARNING" message for an input attempting to override system instructions. |
| [`scan_for_injection_returns_none_for_benign_text`](injection/scan_for_injection_returns_none_for_benign_text.md) | `fn` | A unit test function that verifies the `scan_for_injection` utility correctly identifies benign text as safe. It asserts that scanning a standard README paragraph returns no detection results. |

## Dependencies
- `super`


## Entry Points
* `src/agent/tool_safety_tests/injection.rs`: Module root file. * `scan_for_injection_detects_common_patterns_case_insensitive`: Function verifying injection detection logic. * `scan_for_injection_returns_none_for_benign_text`: Function verifying benign text safety validation.
