use super::*;

#[tokio::test]
async fn sqlite_session_summary_round_trip() {
    let path = std::env::temp_dir().join(format!("omen_test_{}.db", uuid::Uuid::new_v4()));
    let storage = SqliteStorage::new(&path).unwrap();
    let sid = StorageRepo::create_session(&storage, "t", "m")
        .await
        .unwrap();
    StorageRepo::save_session_summary(&storage, &sid, "hello")
        .await
        .unwrap();
    let got = StorageRepo::load_session_summary(&storage, &sid)
        .await
        .unwrap();
    assert_eq!(got.as_deref(), Some("hello"));
    let _ = std::fs::remove_file(&path);
}
