## handle_event

**Syntax:**
```rs
handle_event(&mut self, event: Event<'_>, start_char: usize, end_char: usize)
```

**Description:**
Processes a single incoming markdown event (such as text, tags, or breaks) and updates the document's internal state by pushing appropriate segments to the output buffer.

**Parameters:**
- `event` — The specific type of event received from the parser (e.g., `Event::Text`, `Event::Start`).
- `start_char` — The starting character index within the original source text corresponding to this event segment.
- `end_char` — The ending character index within the original source text corresponding to this event segment.

**Example:**
```rs
// Assuming 'self' is an instance of the processor struct:
self.handle_event(Event::Text("Hello".into()), 0, 5);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [start_tag](start_tag.md)
- [end_tag](end_tag.md)
- [handle_table_event](handle_table_event.md)
- [push_text](push_text.md)
- [push_segment](push_segment.md)
- [push_soft_break](push_soft_break.md)
- [push_hard_break](push_hard_break.md)
- [push_rule](push_rule.md)
<!-- OMEN:SEE_ALSO:END -->
