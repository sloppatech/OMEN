## health_check

**Syntax:**
```rs
pub async fn health_check(&self) -> bool
```

**Description:**
Performs an asynchronous health check by sending a GET request to the `/healthz` endpoint of the configured Qdrant URL. Returns `true` if the service responds with a successful status code, otherwise returns `false`.

**Parameters:**
- None

**Returns:**
`bool` — Indicates whether the remote service is healthy (`true`) or unreachable/unhealthy (`false`).

**Example:**
```rs
let db = VectorDb::new(config);
if db.health_check().await {
    println!("Service is up.");
} else {
    eprintln!("Health check failed.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryHit](MemoryHit.md)
- [GenericHit](GenericHit.md)
- [VectorDb](VectorDb.md)
- [new](new.md)
- [embed_model_id](embed_model_id.md)
- [ensure_embed_model_loaded](ensure_embed_model_loaded.md)
- [collection_url](collection_url.md)
- [ensure_collection](ensure_collection.md)
<!-- OMEN:SEE_ALSO:END -->
