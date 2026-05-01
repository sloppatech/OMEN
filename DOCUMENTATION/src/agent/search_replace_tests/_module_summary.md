# Module: `src/agent/search_replace_tests`

## Purpose
Module contains unit tests for search/replace operations and indentation handling logic.

## Architecture
Includes `src/agent/search_replace_tests/relative_indent.rs` and `src/agent/search_replace_tests/replace.rs`. Both modules depend on `super`. Organized around specific test functions validating replacement accuracy and indenter integrity.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`exact_replace_works`](replace/exact_replace_works.md) | `fn` | This unit test verifies that the `flexible_search_replace` function correctly performs an exact string replacement when the search term is found within the input text. It ensures that the specific substring "b\n" is replaced with "B\n" while preserving the rest of the content structure. |
| [`relative_indent_round_trip`](relative_indent/relative_indent_round_trip.md) | `fn` | Verifies the round-trip integrity of the `RelativeIndenter` by ensuring that converting an input string to relative indentation and back to absolute indentation yields the original text. This function acts as a unit test for the consistency of relative and absolute conversion methods. |

## Dependencies
- `super`


## Entry Points
- `exact_replace_works`: Verifies exact string replacement logic for found search terms. - `relative_indent_round_trip`: Verifies round-trip consistency between relative and absolute indentation.
