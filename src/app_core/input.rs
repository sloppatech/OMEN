use crate::editor_core::{ActionContext, BufferAction, EditEvent, NavigationAction};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::Serialize;
use unicode_width::UnicodeWidthChar;

pub fn handle_text_input_selection(
    key: KeyEvent,
    mut cursor: usize,
    mut selection: Option<(usize, usize)>,
    char_count: usize,
    content: &str,
    width: u16,
    height: u16,
) -> (usize, Option<(usize, usize)>) {
    let old_cursor = cursor;
    match key.code {
        KeyCode::Left => {
            if cursor > 0 {
                cursor -= 1;
            }
        }
        KeyCode::Right => {
            if cursor < char_count {
                cursor += 1;
            }
        }
        KeyCode::Up => {
            let (l, c) = get_visual_pos(content, cursor, width as usize);
            if l > 0 {
                cursor = get_raw_pos_from_visual(content, l - 1, c, width as usize);
            }
        }
        KeyCode::Down => {
            let (l, c) = get_visual_pos(content, cursor, width as usize);
            cursor = get_raw_pos_from_visual(content, l + 1, c, width as usize);
        }
        KeyCode::PageUp => {
            let (l, c) = get_visual_pos(content, cursor, width as usize);
            let tl = l.saturating_sub(height as usize);
            cursor = get_raw_pos_from_visual(content, tl, c, width as usize);
        }
        KeyCode::PageDown => {
            let (l, c) = get_visual_pos(content, cursor, width as usize);
            let tl = l + height as usize;
            cursor = get_raw_pos_from_visual(content, tl, c, width as usize);
        }
        _ => return (cursor, selection),
    }
    if key.modifiers.contains(KeyModifiers::SHIFT) {
        if let Some((s, _)) = selection {
            selection = Some((s, cursor));
        } else {
            selection = Some((old_cursor, cursor));
        }
    } else {
        selection = None;
    }
    (cursor, selection)
}

pub fn get_visual_pos(content: &str, raw_pos: usize, width: usize) -> (usize, usize) {
    if width == 0 {
        return (0, 0);
    }

    // raw_pos is a *character index* (not byte index). Track visual wrapping and newlines.
    let mut v_line: usize = 0;
    let mut v_col: usize = 0;
    for (i, ch) in content.chars().enumerate() {
        if i >= raw_pos {
            break;
        }
        if ch == '\n' {
            v_line += 1;
            v_col = 0;
            continue;
        }
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0).max(1);
        if v_col + cw > width && v_col > 0 {
            v_line += 1;
            v_col = 0;
        }
        v_col += cw;
    }
    (v_line, v_col.min(width.saturating_sub(1)))
}

pub fn get_raw_pos_from_visual(
    content: &str,
    visual_line: usize,
    visual_col: usize,
    width: usize,
) -> usize {
    if width == 0 {
        return 0;
    }

    // Return a *character index* (not byte index) corresponding to a visual position.
    let target_line = visual_line;
    let target_col = visual_col.min(width.saturating_sub(1));

    let mut v_line: usize = 0;
    let mut v_col: usize = 0;
    for (i, ch) in content.chars().enumerate() {
        if v_line == target_line && v_col == target_col {
            return i;
        }
        if ch == '\n' {
            v_line += 1;
            v_col = 0;
            continue;
        }
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0).max(1);
        if v_col + cw > width && v_col > 0 {
            v_line += 1;
            v_col = 0;
        }
        if v_line == target_line && v_col == target_col {
            return i;
        }
        v_col += cw;
    }
    content.chars().count()
}

pub fn update_picker_scroll(
    cursor: usize,
    scroll: usize,
    page: usize,
    options_len: usize,
) -> (usize, usize) {
    let page = page.max(1);
    let mut new_cursor = cursor;
    let mut new_scroll = scroll;

    if new_cursor < new_scroll {
        new_scroll = new_cursor;
    } else if new_cursor >= new_scroll + page {
        new_scroll = new_cursor.saturating_sub(page.saturating_sub(1));
    }

    new_cursor = new_cursor.min(options_len.saturating_sub(1));
    (new_cursor, new_scroll)
}

#[derive(Clone, Copy, Debug)]
pub enum PickerNav {
    Up,
    Down,
    PageUp,
    PageDown,
}

pub fn update_picker_from_nav(
    cursor: usize,
    scroll: usize,
    nav: PickerNav,
    options_len: usize,
) -> (usize, usize) {
    let page = 10usize;
    let new_cursor = match nav {
        PickerNav::Up => cursor.saturating_sub(1),
        PickerNav::Down => (cursor + 1).min(options_len.saturating_sub(1)),
        PickerNav::PageUp => cursor.saturating_sub(page),
        PickerNav::PageDown => (cursor + page).min(options_len.saturating_sub(1)),
    };
    update_picker_scroll(new_cursor, scroll, page, options_len)
}

pub fn handle_artifact_key(key: KeyEvent, _ctx: &ActionContext) -> Option<BufferAction> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);

    let action: Option<BufferAction> = match key.code {
        KeyCode::Char('z') if ctrl => Some(BufferAction::Undo),
        KeyCode::Char('y') if ctrl => Some(BufferAction::Redo),
        KeyCode::Char('a') if ctrl => Some(BufferAction::Edit(EditEvent::ReplaceAll {
            query: String::new(),
            replacement: String::new(),
        })),
        KeyCode::Char('k') if ctrl => Some(BufferAction::Edit(EditEvent::CutLine)),
        KeyCode::Char(c) if !ctrl && !alt => Some(BufferAction::Edit(EditEvent::InsertChar(c))),
        KeyCode::Enter => Some(BufferAction::Edit(EditEvent::InsertNewline)),
        KeyCode::Tab => Some(BufferAction::Edit(EditEvent::InsertTab(4))),
        KeyCode::Backspace if alt => Some(BufferAction::Edit(EditEvent::DeleteWordLeft)),
        KeyCode::Backspace => Some(BufferAction::Edit(EditEvent::Backspace)),
        KeyCode::Delete if ctrl => Some(BufferAction::Edit(EditEvent::DeleteWordRight)),
        KeyCode::Delete => Some(BufferAction::Edit(EditEvent::Delete)),
        KeyCode::Left if alt && shift => Some(BufferAction::Navigate(NavigationAction::WordLeft {
            selecting: true,
        })),
        KeyCode::Right if alt && shift => {
            Some(BufferAction::Navigate(NavigationAction::WordRight {
                selecting: true,
            }))
        }
        KeyCode::Left if alt => Some(BufferAction::Navigate(NavigationAction::WordLeft {
            selecting: false,
        })),
        KeyCode::Right if alt => Some(BufferAction::Navigate(NavigationAction::WordRight {
            selecting: false,
        })),
        KeyCode::Left if shift => Some(BufferAction::Navigate(NavigationAction::MoveLeft {
            selecting: true,
        })),
        KeyCode::Right if shift => Some(BufferAction::Navigate(NavigationAction::MoveRight {
            selecting: true,
        })),
        KeyCode::Up if shift => Some(BufferAction::Navigate(NavigationAction::MoveUp {
            selecting: true,
        })),
        KeyCode::Down if shift => Some(BufferAction::Navigate(NavigationAction::MoveDown {
            selecting: true,
        })),
        KeyCode::Left => Some(BufferAction::Navigate(NavigationAction::MoveLeft {
            selecting: false,
        })),
        KeyCode::Right => Some(BufferAction::Navigate(NavigationAction::MoveRight {
            selecting: false,
        })),
        KeyCode::Up => Some(BufferAction::Navigate(NavigationAction::MoveUp {
            selecting: false,
        })),
        KeyCode::Down => Some(BufferAction::Navigate(NavigationAction::MoveDown {
            selecting: false,
        })),
        KeyCode::Home => Some(BufferAction::Navigate(NavigationAction::LineStart {
            selecting: false,
        })),
        KeyCode::End => Some(BufferAction::Navigate(NavigationAction::LineEnd {
            selecting: false,
        })),
        KeyCode::PageUp => Some(BufferAction::Navigate(NavigationAction::PageUp {
            selecting: false,
        })),
        KeyCode::PageDown => Some(BufferAction::Navigate(NavigationAction::PageDown {
            selecting: false,
        })),
        _ => None,
    };

    let _ = (ctrl, shift);
    action
}

pub enum OverlayAction {
    None,
    Close,
    CloseAndFocusInput,
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    TabLeft,
    TabRight,
    Refresh,
    OpenLatestEvalResult,
    OpenLatestEvalAnalysis,
    OpenLatestEvalRunLog,
    OpenLatestEvalStdout,
    OpenLatestEvalStderr,
    CursorUp,
    CursorDown,
    Delete,
    ToggleMark,
    MarkAll,
    UnmarkAll,
    EnterDeleteMode,
    ConfirmDelete,
    CancelDelete,
    SelectConfirm,
    SelectCancel,
    SelectSessionAllow,
    ToggleItem,
    Connect,
    Disconnect,
    ToolSelectLeft,
    ToolSelectRight,
    ToolConfirm,
    ToolAllowSession,
    ToolCancel,
    ToolConfirmIndex(usize),
    DeleteCommand,
    AddCommand,
    EditCommand,
}

#[derive(Clone, Debug, Serialize)]
pub enum InputEditOp {
    InsertChar(char),
    InsertStr(String),
    Backspace,
    Clear,
    Set(String),
}

pub fn handle_help_overlay_input(key: KeyEvent) -> OverlayAction {
    match key.code {
        KeyCode::Esc | KeyCode::F(1) => OverlayAction::Close,
        KeyCode::Up => OverlayAction::ScrollUp,
        KeyCode::Down => OverlayAction::ScrollDown,
        KeyCode::PageUp => OverlayAction::ScrollPageUp,
        KeyCode::PageDown => OverlayAction::ScrollPageDown,
        _ => OverlayAction::None,
    }
}

pub fn handle_health_overlay_input(key: KeyEvent) -> OverlayAction {
    match key.code {
        KeyCode::Esc => OverlayAction::Close,
        KeyCode::Up => OverlayAction::ScrollUp,
        KeyCode::Down => OverlayAction::ScrollDown,
        KeyCode::PageUp => OverlayAction::ScrollPageUp,
        KeyCode::PageDown => OverlayAction::ScrollPageDown,
        KeyCode::Left => OverlayAction::TabLeft,
        KeyCode::Right => OverlayAction::TabRight,
        KeyCode::Char('r') | KeyCode::Char('R') => OverlayAction::Refresh,
        KeyCode::Char('o') | KeyCode::Char('O') => OverlayAction::OpenLatestEvalResult,
        KeyCode::Char('a') | KeyCode::Char('A') => OverlayAction::OpenLatestEvalAnalysis,
        KeyCode::Char('l') | KeyCode::Char('L') => OverlayAction::OpenLatestEvalRunLog,
        KeyCode::Char('s') | KeyCode::Char('S') => OverlayAction::OpenLatestEvalStdout,
        KeyCode::Char('e') | KeyCode::Char('E') => OverlayAction::OpenLatestEvalStderr,
        _ => OverlayAction::None,
    }
}

pub fn handle_session_delete_input(key: KeyCode, marked_count: usize) -> OverlayAction {
    match key {
        KeyCode::Esc => OverlayAction::Close,
        KeyCode::Up => OverlayAction::CursorUp,
        KeyCode::Down => OverlayAction::CursorDown,
        KeyCode::Char(' ') => OverlayAction::ToggleItem,
        KeyCode::Char('a') => OverlayAction::MarkAll,
        KeyCode::Char('u') => OverlayAction::UnmarkAll,
        KeyCode::Delete if marked_count > 0 => OverlayAction::EnterDeleteMode,
        _ => OverlayAction::None,
    }
}

pub fn handle_session_normal_input(key: KeyCode) -> OverlayAction {
    match key {
        KeyCode::Esc => OverlayAction::CloseAndFocusInput,
        KeyCode::Up => OverlayAction::CursorUp,
        KeyCode::Down => OverlayAction::CursorDown,
        KeyCode::Enter => OverlayAction::SelectConfirm,
        KeyCode::Delete => OverlayAction::Delete,
        KeyCode::Char('d') | KeyCode::Char('D') => OverlayAction::EnterDeleteMode,
        _ => OverlayAction::None,
    }
}

pub fn handle_session_delete_confirm_input(key: KeyCode) -> OverlayAction {
    match key {
        KeyCode::Left => OverlayAction::CursorUp,
        KeyCode::Right => OverlayAction::CursorDown,
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => OverlayAction::ConfirmDelete,
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => OverlayAction::CancelDelete,
        _ => OverlayAction::None,
    }
}

pub fn handle_mcp_servers_input(key: KeyCode) -> OverlayAction {
    match key {
        KeyCode::Esc => OverlayAction::CloseAndFocusInput,
        KeyCode::Up => OverlayAction::CursorUp,
        KeyCode::Down => OverlayAction::CursorDown,
        KeyCode::Char('c') | KeyCode::Char('C') => OverlayAction::Connect,
        KeyCode::Char('d') | KeyCode::Char('D') => OverlayAction::Disconnect,
        _ => OverlayAction::None,
    }
}

pub fn handle_security_settings_input(key: KeyCode) -> OverlayAction {
    match key {
        KeyCode::Esc => OverlayAction::CloseAndFocusInput,
        KeyCode::Up => OverlayAction::CursorUp,
        KeyCode::Down => OverlayAction::CursorDown,
        KeyCode::Char(' ') | KeyCode::Enter => OverlayAction::ToggleItem,
        KeyCode::Delete => OverlayAction::DeleteCommand,
        KeyCode::Char('a') | KeyCode::Insert => OverlayAction::AddCommand,
        _ => OverlayAction::None,
    }
}

pub fn handle_model_change_input(key: KeyCode, modifiers: KeyModifiers) -> OverlayAction {
    match key {
        KeyCode::Left => OverlayAction::CursorUp,
        KeyCode::Right => OverlayAction::CursorDown,
        KeyCode::Enter => OverlayAction::SelectConfirm,
        KeyCode::Char('y') => OverlayAction::SelectConfirm,
        KeyCode::Char('n') | KeyCode::Esc => OverlayAction::SelectCancel,
        _ => {
            if modifiers.contains(KeyModifiers::CONTROL) && matches!(key, KeyCode::Char('c')) {
                OverlayAction::SelectCancel
            } else {
                OverlayAction::None
            }
        }
    }
}

pub fn handle_tool_confirm_input(key: KeyCode, current_index: usize) -> OverlayAction {
    match key {
        KeyCode::Left => OverlayAction::ToolSelectLeft,
        KeyCode::Right => OverlayAction::ToolSelectRight,
        KeyCode::Char('y') => OverlayAction::ToolConfirm,
        KeyCode::Char('s') => OverlayAction::ToolAllowSession,
        KeyCode::Char('n') => OverlayAction::ToolCancel,
        KeyCode::Enter => OverlayAction::ToolConfirmIndex(current_index),
        _ => OverlayAction::None,
    }
}

pub fn navigate_cursor(current: usize, min: usize, max: usize, direction: OverlayAction) -> usize {
    match direction {
        OverlayAction::CursorUp | OverlayAction::ToolSelectLeft => {
            if current > min {
                current - 1
            } else {
                current
            }
        }
        OverlayAction::CursorDown | OverlayAction::ToolSelectRight => {
            if current < max {
                current + 1
            } else {
                current
            }
        }
        _ => current,
    }
}

pub fn normalize_pasted_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn key_event_text_fragment_for_paste(key: KeyEvent) -> Option<String> {
    if key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
        return None;
    }

    match key.code {
        KeyCode::Char(c) => Some(c.to_string()),
        KeyCode::Enter => Some("\n".to_string()),
        KeyCode::Tab => Some("\t".to_string()),
        _ => None,
    }
}

pub fn paste_text_from_key_burst(keys: &[KeyEvent]) -> Option<String> {
    if keys.len() < 2 {
        return None;
    }

    let mut text = String::new();
    let mut saw_newline = false;
    let mut saw_text_after_newline = false;
    let mut chars_before_newline = 0usize;

    for key in keys {
        let fragment = key_event_text_fragment_for_paste(*key)?;
        if fragment == "\n" {
            saw_newline = true;
        } else if saw_newline {
            saw_text_after_newline = true;
        } else {
            chars_before_newline += fragment.chars().count();
        }
        text.push_str(&fragment);
    }

    let looks_like_paste = saw_text_after_newline
        || (saw_newline && chars_before_newline >= 8)
        || (!saw_newline && text.chars().count() >= 4);
    looks_like_paste.then(|| normalize_pasted_text(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_pasted_text_rewrites_windows_and_carriage_returns() {
        assert_eq!(normalize_pasted_text("a\r\nb\rc"), "a\nb\nc");
    }

    #[test]
    fn paste_text_from_key_burst_detects_multiline_paste_sequences() {
        let burst = vec![
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE),
        ];

        assert_eq!(paste_text_from_key_burst(&burst).as_deref(), Some("ab\nc"));
    }

    #[test]
    fn paste_text_from_key_burst_does_not_swallow_short_manual_submit_sequences() {
        let burst = vec![
            KeyEvent::new(KeyCode::Char('h'), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        ];

        assert_eq!(paste_text_from_key_burst(&burst), None);
    }
}
