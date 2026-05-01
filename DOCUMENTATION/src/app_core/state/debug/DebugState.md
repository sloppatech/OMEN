## DebugState

**Syntax:**
```rs
pub struct DebugState {
    pub output: String,
    pub scroll: u16,
    pub autoscroll: bool,
}
```

**Description:**
Represents the current state of a debug console interface. It tracks the log content, display position, and auto-scrolling behavior.

**Parameters:**
- `output` — The accumulated text log output from the application.
- `scroll` — The vertical scroll offset (line number) currently displayed.
- `autoscroll` — Indicates whether the view automatically follows new output (true) or remains static (false).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [cap_output](cap_output.md)
- [append](append.md)
<!-- OMEN:SEE_ALSO:END -->
