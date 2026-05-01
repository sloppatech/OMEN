## looks_like_path_listing

**Syntax:**
```rs
fn looks_like_path_listing(line: &str) -> bool
```

**Description:**
Checks if the provided string appears to be a file system path listing by verifying it starts with common directory prefixes (`/`, `./`, or `../`), contains no spaces, and is longer than three characters.

**Parameters:**
- `line` — The input string that needs to be validated as a potential path listing.

**Returns:**
A boolean value that is true if the string matches the criteria for a path listing, otherwise it returns false.

**Example:**
```rs
// Checks if "src/main.rs" looks like a path.
let is_path = looks_like_path_listing("src/main.rs"); // true

// Fails because it contains a space.
let not_path = looks_like_path_listing("my file name"); // false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CompressedShellOutput](CompressedShellOutput.md)
- [compress_shell_output](compress_shell_output.md)
- [to_artifact](to_artifact.md)
- [build_summary](build_summary.md)
- [summarize_stream](summarize_stream.md)
- [is_error_line](is_error_line.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
<!-- OMEN:SEE_ALSO:END -->
