## format_elapsed

**Syntax:**
```rs
pub(super) fn format_elapsed(d: std::time::Duration) -> String;
```

**Description:**
Formats a duration into a human-readable string indicating elapsed time in seconds or minutes, enclosed in parentheses.

**Parameters:**
- `d` — The `std::time::Duration` to be formatted.

**Returns:**
A `String` containing the duration formatted as either " (Xs)" if less than 60 seconds, or " (Xm)" if 60 seconds or more, where X is the integer count of seconds or minutes.

**Example:**
```rs
// Input: Duration::from_secs(30)
// Output: " (30s)"

// Input: Duration::from_secs(125)
// Output: " (2m)"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_status_bar](draw_status_bar.md)
- [StatusBarState](StatusBarState.md)
- [draw_status](draw_status.md)
<!-- OMEN:SEE_ALSO:END -->
