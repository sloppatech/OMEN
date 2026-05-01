## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>>
```

**Description:**
Asynchronously retrieves a list of all stored sessions from the PostgreSQL database. The results are ordered by creation date in descending order and include session metadata such as ID, name, creation timestamp, and associated model.

**Parameters:**
- *None* (Instance method taking `self`)

**Returns:**
A `Result` containing a vector of tuples, where each tuple holds:
1. Session `id` (`String`)
2. Session `name` (`String`)
3. Creation timestamp (`DateTime<Utc>`)
4. Associated `model` name (`Option<String>`, `None` if not set)

**Example:**
```rs
// Assuming 'storage' is an initialized instance of the storage manager
let sessions = match storage.list_sessions().await {
    Ok(list) => println!("Found {} sessions", list.len()),
    Err(e) => eprintln!("Failed to list sessions: {}", e),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [sessions_table](sessions_table.md)
- [list_sessions](list_sessions_2.md)
- [PostgresStorage](PostgresStorage.md)
- [connect](connect.md)
- [messages_table](messages_table.md)
- [init](init.md)
- [create_session](create_session.md)
- [save_message](save_message.md)
<!-- OMEN:SEE_ALSO:END -->
