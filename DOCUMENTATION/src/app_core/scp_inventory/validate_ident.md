## validate_ident

**Syntax:**
```rs
fn validate_ident(ident: &str) -> anyhow::Result<()>
```

**Description:**
Validates that a given identifier string is non-empty and contains only ASCII alphanumeric characters or underscores. Returns an error if the input fails these checks.

**Parameters:**
- `ident` — The identifier string to validate.

**Returns:**
- `Ok(())` if the identifier is valid.
- `Err(anyhow::Error)` with a descriptive message if the identifier is empty or contains invalid characters.

**Example:**
```rs
// Valid usage
match validate_ident("user_name_123") {
    Ok(_) => println!("Valid identifier"),
    Err(e) => eprintln!("Failed: {}", e),
}

// Invalid usage (contains special char)
if let Err(e) = validate_ident("user-name") {
    println!("Error: {}", e); // "invalid identifier: user-name"
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpArtifact](ScpArtifact.md)
- [SessionLastScp](SessionLastScp.md)
- [parse_scp_build_output](parse_scp_build_output.md)
- [upsert_artifact_from_config](upsert_artifact_from_config.md)
- [set_session_last_scp_from_config](set_session_last_scp_from_config.md)
- [get_session_last_scp_from_config](get_session_last_scp_from_config.md)
- [list_artifacts_from_config](list_artifacts_from_config.md)
- [sqlite_init](sqlite_init.md)
<!-- OMEN:SEE_ALSO:END -->
