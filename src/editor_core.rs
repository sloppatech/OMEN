use std::time::{Duration, Instant};

use unicode_segmentation::UnicodeSegmentation;

const UNDO_GROUP_THRESHOLD: Duration = Duration::from_millis(900);

mod buffer;

#[allow(unused_imports)]
pub use buffer::{grapheme_byte_index, grapheme_count};

#[derive(Clone, Debug)]
pub struct EditorBuffer {
    lines: Vec<String>,
    pub cursor: Cursor,
    pub extra_cursors: Vec<Cursor>,
    pub scroll_x: usize,
    pub scroll_y: usize,
    pending_group: Option<PendingEditGroup>,
    undo_stack: Vec<EditRecord>,
    redo_stack: Vec<EditRecord>,
}

#[derive(Clone, Debug, Default)]
pub struct Cursor {
    pub x: usize,
    pub y: usize,
    pub desired_x: usize,
    pub selection_anchor: Option<Position>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Debug)]
struct EditRecord {
    delta: TextDelta,
    inverse: TextDelta,
    before_cursor: Cursor,
    before_extra_cursors: Vec<Cursor>,
    after_cursor: Cursor,
    after_extra_cursors: Vec<Cursor>,
}

#[derive(Clone, Debug)]
struct PendingEditGroup {
    before_text: String,
    before_cursor: Cursor,
    before_extra_cursors: Vec<Cursor>,
    kind: EditKind,
    timestamp: Instant,
}

#[derive(Clone, Debug)]
struct TextDelta {
    start: Position,
    deleted: String,
    inserted: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditKind {
    Insert,
    Delete,
    Structural,
}

pub struct VisibleLine {
    pub text: String,
    pub selection: Option<(usize, usize)>,
    pub secondary_cursor_columns: Vec<usize>,
}

#[derive(Clone, Copy)]
struct VisualRow {
    line_index: usize,
    start: usize,
    end: usize,
}

pub enum EditEvent {
    InsertChar(char),
    InsertTab(usize),
    InsertNewline,
    Backspace,
    Delete,
    DeleteWordLeft,
    DeleteWordRight,
    ReplaceSelectionOrInsert(String),
    ReplaceAll { query: String, replacement: String },
    CutLine,
}

pub enum EditOutcome {
    Unchanged,
    Changed,
}

pub struct ActionContext {
    pub wrap_width: usize,
    pub page_height: usize,
}

pub enum BufferAction {
    Edit(EditEvent),
    Navigate(NavigationAction),
    Undo,
    Redo,
}

pub enum NavigationAction {
    MoveLeft { selecting: bool },
    MoveRight { selecting: bool },
    MoveUp { selecting: bool },
    MoveDown { selecting: bool },
    WordLeft { selecting: bool },
    WordRight { selecting: bool },
    LineStart { selecting: bool },
    LineEnd { selecting: bool },
    PageUp { selecting: bool },
    PageDown { selecting: bool },
}

pub enum BufferActionResult {
    Unchanged,
    Changed,
}
