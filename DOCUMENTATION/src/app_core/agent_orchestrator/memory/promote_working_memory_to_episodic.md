## promote_working_memory_to_episodic

**Syntax:**
```rs
pub(super) async fn promote_working_memory_to_episodic(
    config: &Config,
) -> Result<usize, DomainError>
```

**Description:**
Transitions memory items from the 'working' tier to the 'episodic' tier within the configured storage backend.

**Parameters:**
- `config` — A reference to the global configuration containing memory enablement status and storage backend details.

**Returns:**
The number of successfully promoted memory items as a `usize`, or a `DomainError` if the database operation fails.

**Example:**
```rs
let updated_count = promote_working_memory_to_episodic(&config).await?;
println!("Promoted {} items to episodic memory.", updated_count);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_assistant_if_nonempty](record_assistant_if_nonempty.md)
<!-- OMEN:SEE_ALSO:END -->
