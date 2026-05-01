## write_warn

**Syntax:**
```rs
fn write_warn(msg: String) -> std::io::Result<()>
```

**Description:**
Appends a timestamped warning message to the `error.log` file, creating the file if it does not already exist.

**Parameters:**
- `msg` — The warning message to be logged.

**Returns:**
`Ok(())` on success, or an `Err` containing an I/O error if the file cannot be opened or written to.

**Example:**
```rs
write_warn("Compaction threshold exceeded".to_string())?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [estimate_message_tokens](estimate_message_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
<!-- OMEN:SEE_ALSO:END -->
