## collect_input_key_burst

**Syntax:**
```rs
fn collect_input_key_burst(
    first: crossterm::event::KeyEvent,
    pending_events: &mut VecDeque<Event>,
) -> Result<Vec<crossterm::event::KeyEvent>, Box<dyn Error>>
```

**Description:**
Collects an initial key event and then polls for subsequent sequential key presses that represent continuous text input (a "burst"). If a non-key press or a different type of event is encountered, the function stops collecting keys and saves the interrupting event to `pending_events`.

**Parameters:**
- `first` — The initial key event that started the potential burst.
- `pending_events` — A mutable container where any events that interrupt the key sequence are stored for later processing.

**Returns:**
A `Result` containing a vector of all consecutive `KeyEvent`s collected during the input burst, or an error if polling fails.

**Example:**
```rs
// Assume 'initial_key' is the first event read from stdin.
let mut pending = VecDeque::new();
match collect_input_key_burst(initial_key, &mut pending) {
    Ok(keys) => println!("Collected {} keystrokes.", keys.len()),
    Err(e) => eprintln!("Error collecting input: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [process_terminal_event](process_terminal_event.md)
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [default_document_module_snippet](default_document_module_snippet.md)
<!-- OMEN:SEE_ALSO:END -->
