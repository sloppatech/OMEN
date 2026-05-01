## sqlite_session_summary_round_trip

**Description:**
Verifies that a session summary can be successfully saved to and loaded from an SQLite storage backend, ensuring data integrity across the round-trip operation.

**Example:**
```rs
// Minimal usage logic extracted from test context:
let path = std::env::temp_dir().join("omen_test.db");
let storage = SqliteStorage::new(&path).unwrap();
let sid = StorageRepo::create_session(&storage, "t", "m").await.unwrap();

// Save the summary
StorageRepo::save_session_summary(&storage, &sid, "hello").await.unwrap();

// Load and verify the summary
let got = StorageRepo::load_session_summary(&storage, &sid).await.unwrap();
assert_eq!(got.as_deref(), Some("hello"));
```
