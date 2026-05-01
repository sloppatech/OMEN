# Module: `src/storage/sqlite_tests`

## Purpose
Verifies session summary integrity across SQLite storage round-trip operations within the test suite.

## Architecture
Contains a single source file `session_summary.rs` dependent on the parent module (`super`).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`sqlite_session_summary_round_trip`](session_summary/sqlite_session_summary_round_trip.md) | `fn` | Verifies that a session summary can be successfully saved to and loaded from an SQLite storage backend, ensuring data integrity across the round-trip operation. |

## Dependencies
- `super`


## Entry Points
- `sqlite_session_summary_round_trip`: Function validating save and load cycles for session summaries.
