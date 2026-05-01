use pulldown_cmark::{Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use ratatui::{
    style::{Modifier, Style},
    text::{Line, Span, Text},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKind {
    Prose,
    CodeFence,
    CodeFenceMarker(String),
    Header,
    ListItem,
    NumberedListItem,
    BlockQuote,
    HorizontalRule,
}

#[derive(Clone, Copy)]
struct StyledChar {
    ch: char,
    style: Style,
    source_idx: usize,
}

#[derive(Clone)]
struct RenderLine {
    kind: LineKind,
    chars: Vec<StyledChar>,
}

impl RenderLine {
    fn plain_text(&self) -> String {
        self.chars.iter().map(|c| c.ch).collect()
    }
}

struct RenderModel {
    lines: Vec<RenderLine>,
}

#[derive(Clone, Copy)]
struct StyleSet {
    prose: Style,
    code_block: Style,
    code_inline: Style,
    header: Style,
    quote: Style,
    link: Style,
    rule: Style,
    footnote: Style,
}

#[derive(Clone)]
struct ListState {
    ordered: bool,
    next_index: u64,
}

#[derive(Clone)]
struct ItemState {
    marker: String,
    used_marker: bool,
}

#[derive(Clone)]
struct FootnoteState {
    label: String,
    used_marker: bool,
}

#[derive(Clone)]
struct InlineState {
    emphasis: usize,
    strong: usize,
    strike: usize,
    link: usize,
}

#[derive(Clone)]
struct Segment {
    text: String,
    style: Style,
    source_start: usize,
    source_end: usize,
}

#[derive(Clone)]
struct PendingBlock {
    kind: LineKind,
    first_prefix: Vec<Segment>,
    continuation_prefix: Vec<Segment>,
    segments: Vec<Segment>,
    verbatim: bool,
}

struct LinkState {
    start_len: usize,
    dest: String,
    is_image: bool,
}

struct TableBuilder {
    alignments: Vec<Alignment>,
    rows: Vec<Vec<String>>,
    current_row: Vec<String>,
    current_cell: String,
    saw_table_head_end: bool,
    anchor: usize,
}

struct Renderer {
    width: usize,
    styles: StyleSet,
    lines: Vec<RenderLine>,
    current_block: Option<PendingBlock>,
    list_stack: Vec<ListState>,
    item_stack: Vec<ItemState>,
    blockquote_level: usize,
    footnote_def: Option<FootnoteState>,
    inline: InlineState,
    link_stack: Vec<LinkState>,
    table: Option<TableBuilder>,
}

impl Renderer {
    fn new(width: usize, styles: StyleSet) -> Self {
        Self {
            width,
            styles,
            lines: Vec::new(),
            current_block: None,
            list_stack: Vec::new(),
            item_stack: Vec::new(),
            blockquote_level: 0,
            footnote_def: None,
            inline: InlineState {
                emphasis: 0,
                strong: 0,
                strike: 0,
                link: 0,
            },
            link_stack: Vec::new(),
            table: None,
        }
    }

    fn render(mut self, content: &str) -> RenderModel {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_FOOTNOTES);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);

        for (event, range) in Parser::new_ext(content, options).into_offset_iter() {
            let start_char = byte_to_char_idx(content, range.start);
            let end_char = byte_to_char_idx(content, range.end);
            self.handle_event(event, start_char, end_char);
        }

        self.flush_block();
        RenderModel { lines: self.lines }
    }

    fn handle_event(&mut self, event: Event<'_>, start_char: usize, end_char: usize) {
        if self.table.is_some() {
            if self.handle_table_event(&event, start_char) {
                return;
            }
        }

        match event {
            Event::Start(tag) => self.start_tag(tag, start_char),
            Event::End(tag) => self.end_tag(tag),
            Event::Text(text) => self.push_text(&text, start_char, end_char),
            Event::Code(text) => {
                let style = self.styles.code_inline;
                self.push_segment(text.into_string(), style, start_char, end_char);
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                self.push_text(&text, start_char, end_char);
            }
            Event::FootnoteReference(label) => {
                let style = self.styles.footnote;
                let text = format!("[^{}]", label);
                self.push_segment(text, style, start_char, end_char.max(start_char + 1));
            }
            Event::SoftBreak => self.push_soft_break(start_char),
            Event::HardBreak => self.push_hard_break(start_char),
            Event::Rule => self.push_rule(start_char),
            Event::TaskListMarker(checked) => {
                let marker = if checked { "[x] " } else { "[ ] " };
                self.ensure_paragraph(start_char);
                let style = self.current_inline_style();
                self.push_segment(marker.to_string(), style, start_char, start_char + 1);
            }
        }
    }

    fn start_tag(&mut self, tag: Tag<'_>, start_char: usize) {
        match tag {
            Tag::Paragraph => self.start_paragraph(start_char),
            Tag::Heading { level, .. } => self.start_heading(level as u8, start_char),
            Tag::BlockQuote => {
                self.flush_block();
                self.blockquote_level += 1;
            }
            Tag::CodeBlock(kind) => self.start_code_block(kind, start_char),
            Tag::List(start) => self.list_stack.push(ListState {
                ordered: start.is_some(),
                next_index: start.unwrap_or(1),
            }),
            Tag::Item => {
                self.flush_block();
                let marker = if let Some(state) = self.list_stack.last_mut() {
                    if state.ordered {
                        let marker = format!("{}. ", state.next_index);
                        state.next_index += 1;
                        marker
                    } else {
                        "• ".to_string()
                    }
                } else {
                    "• ".to_string()
                };
                self.item_stack.push(ItemState {
                    marker,
                    used_marker: false,
                });
            }
            Tag::FootnoteDefinition(label) => {
                self.flush_block();
                self.footnote_def = Some(FootnoteState {
                    label: label.into_string(),
                    used_marker: false,
                });
            }
            Tag::Table(alignments) => {
                self.flush_block();
                self.table = Some(TableBuilder {
                    alignments,
                    rows: Vec::new(),
                    current_row: Vec::new(),
                    current_cell: String::new(),
                    saw_table_head_end: false,
                    anchor: start_char,
                });
            }
            Tag::TableHead | Tag::TableRow => {}
            Tag::TableCell => {
                if let Some(table) = self.table.as_mut() {
                    table.current_cell.clear();
                }
            }
            Tag::Emphasis => self.inline.emphasis += 1,
            Tag::Strong => self.inline.strong += 1,
            Tag::Strikethrough => self.inline.strike += 1,
            Tag::Link { dest_url, .. } => {
                self.inline.link += 1;
                self.link_stack.push(LinkState {
                    start_len: self.current_block_len(),
                    dest: dest_url.into_string(),
                    is_image: false,
                });
            }
            Tag::Image { dest_url, .. } => {
                self.inline.link += 1;
                self.link_stack.push(LinkState {
                    start_len: self.current_block_len(),
                    dest: dest_url.into_string(),
                    is_image: true,
                });
            }
            Tag::HtmlBlock => self.start_paragraph(start_char),
            Tag::MetadataBlock(_) => {}
        }
    }

    fn end_tag(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock => self.flush_block(),
            TagEnd::BlockQuote => {
                self.flush_block();
                self.blockquote_level = self.blockquote_level.saturating_sub(1);
            }
            TagEnd::List(_) => {
                self.flush_block();
                self.list_stack.pop();
            }
            TagEnd::Item => {
                self.flush_block();
                self.item_stack.pop();
            }
            TagEnd::FootnoteDefinition => {
                self.flush_block();
                self.footnote_def = None;
            }
            TagEnd::Table => self.flush_table(),
            TagEnd::TableHead => {
                if let Some(table) = self.table.as_mut() {
                    if !table.current_row.is_empty() {
                        table.rows.push(std::mem::take(&mut table.current_row));
                    }
                    table.saw_table_head_end = true;
                }
            }
            TagEnd::TableRow => {
                if let Some(table) = self.table.as_mut() {
                    if !table.current_row.is_empty() {
                        table.rows.push(std::mem::take(&mut table.current_row));
                    }
                }
            }
            TagEnd::TableCell => {
                if let Some(table) = self.table.as_mut() {
                    table
                        .current_row
                        .push(std::mem::take(&mut table.current_cell).trim().to_string());
                }
            }
            TagEnd::Emphasis => self.inline.emphasis = self.inline.emphasis.saturating_sub(1),
            TagEnd::Strong => self.inline.strong = self.inline.strong.saturating_sub(1),
            TagEnd::Strikethrough => self.inline.strike = self.inline.strike.saturating_sub(1),
            TagEnd::Link | TagEnd::Image => {
                self.inline.link = self.inline.link.saturating_sub(1);
                if let Some(link) = self.link_stack.pop() {
                    let block_len = self.current_block_len();
                    if block_len == link.start_len && !link.dest.is_empty() {
                        let fallback = if link.is_image {
                            format!("[image: {}]", link.dest)
                        } else {
                            link.dest
                        };
                        let style = self.current_inline_style();
                        self.push_segment(fallback, style, 0, 0);
                    }
                }
            }
            TagEnd::HtmlBlock | TagEnd::MetadataBlock(_) => self.flush_block(),
        }
    }

    fn handle_table_event(&mut self, event: &Event<'_>, _start_char: usize) -> bool {
        let Some(table) = self.table.as_mut() else {
            return false;
        };

        match event {
            Event::Text(text) | Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) => {
                table.current_cell.push_str(text);
                true
            }
            Event::FootnoteReference(label) => {
                table.current_cell.push_str(&format!("[^{}]", label));
                true
            }
            Event::SoftBreak | Event::HardBreak => {
                table.current_cell.push(' ');
                true
            }
            Event::TaskListMarker(checked) => {
                table
                    .current_cell
                    .push_str(if *checked { "[x] " } else { "[ ] " });
                true
            }
            Event::Rule => {
                table.current_cell.push_str("---");
                true
            }
            Event::Start(Tag::TableCell)
            | Event::End(TagEnd::TableCell)
            | Event::End(TagEnd::TableRow)
            | Event::End(TagEnd::TableHead)
            | Event::End(TagEnd::Table) => false,
            Event::Start(_) | Event::End(_) => true,
        }
    }

    fn push_text(&mut self, text: &str, start_char: usize, end_char: usize) {
        if text.is_empty() {
            return;
        }
        self.ensure_paragraph(start_char);
        let style = self.current_inline_style();
        self.push_segment(text.to_string(), style, start_char, end_char);
    }

    fn push_segment(&mut self, text: String, style: Style, start_char: usize, end_char: usize) {
        if text.is_empty() {
            return;
        }
        if let Some(block) = self.current_block.as_mut() {
            block.segments.push(Segment {
                text,
                style,
                source_start: start_char,
                source_end: end_char.max(start_char),
            });
        }
    }

    fn push_soft_break(&mut self, source_idx: usize) {
        let style = if self
            .current_block
            .as_ref()
            .map(|b| b.verbatim)
            .unwrap_or(false)
        {
            self.styles.code_block
        } else {
            self.current_inline_style()
        };
        if let Some(block) = self.current_block.as_mut() {
            block.segments.push(Segment {
                text: if block.verbatim { "\n" } else { " " }.to_string(),
                style,
                source_start: source_idx,
                source_end: source_idx,
            });
        }
    }

    fn push_hard_break(&mut self, source_idx: usize) {
        self.ensure_paragraph(source_idx);
        let style = if self
            .current_block
            .as_ref()
            .map(|b| b.verbatim)
            .unwrap_or(false)
        {
            self.styles.code_block
        } else {
            self.current_inline_style()
        };
        if let Some(block) = self.current_block.as_mut() {
            block.segments.push(Segment {
                text: "\n".to_string(),
                style,
                source_start: source_idx,
                source_end: source_idx,
            });
        }
    }

    fn push_rule(&mut self, source_idx: usize) {
        self.flush_block();
        let width = self.width.max(1);
        let mut chars = Vec::with_capacity(width);
        for _ in 0..width {
            chars.push(StyledChar {
                ch: '─',
                style: self.styles.rule,
                source_idx,
            });
        }
        self.lines.push(RenderLine {
            kind: LineKind::HorizontalRule,
            chars,
        });
    }

    fn start_paragraph(&mut self, source_idx: usize) {
        if self.current_block.is_some() || self.table.is_some() {
            return;
        }
        let (first_prefix, continuation_prefix, kind) =
            self.block_prefix(LineKind::Prose, source_idx);
        self.current_block = Some(PendingBlock {
            kind,
            first_prefix,
            continuation_prefix,
            segments: Vec::new(),
            verbatim: false,
        });
    }

    fn start_heading(&mut self, level: u8, source_idx: usize) {
        self.flush_block();
        let prefix = match level {
            1 => "━━ ",
            2 => "── ",
            _ => "╌╌ ",
        };
        self.current_block = Some(PendingBlock {
            kind: LineKind::Header,
            first_prefix: self.base_prefix(source_idx, false),
            continuation_prefix: self.base_prefix(source_idx, true),
            segments: vec![Segment {
                text: prefix.to_string(),
                style: self.styles.header,
                source_start: source_idx,
                source_end: source_idx,
            }],
            verbatim: false,
        });
    }

    fn start_code_block(&mut self, kind: CodeBlockKind<'_>, source_idx: usize) {
        self.flush_block();
        let mut first_prefix = self.base_prefix(source_idx, false);
        first_prefix.push(Segment {
            text: "│ ".to_string(),
            style: self.styles.code_block,
            source_start: source_idx,
            source_end: source_idx,
        });
        let mut continuation_prefix = self.base_prefix(source_idx, true);
        continuation_prefix.push(Segment {
            text: "│ ".to_string(),
            style: self.styles.code_block,
            source_start: source_idx,
            source_end: source_idx,
        });
        let mut segments = Vec::new();
        if let CodeBlockKind::Fenced(lang) = kind {
            let lang = lang.into_string();
            if !lang.trim().is_empty() {
                segments.push(Segment {
                    text: format!("[{}]\n", lang.trim()),
                    style: self.styles.code_block,
                    source_start: source_idx,
                    source_end: source_idx,
                });
            }
        }
        self.current_block = Some(PendingBlock {
            kind: LineKind::CodeFence,
            first_prefix,
            continuation_prefix,
            segments,
            verbatim: true,
        });
    }

    fn flush_block(&mut self) {
        let Some(block) = self.current_block.take() else {
            return;
        };

        let rendered = if block.verbatim {
            render_verbatim_block(
                block.kind,
                block.first_prefix,
                block.continuation_prefix,
                block.segments,
                self.width,
            )
        } else {
            render_wrapped_block(
                block.kind,
                block.first_prefix,
                block.continuation_prefix,
                block.segments,
                self.width,
            )
        };
        self.lines.extend(rendered);
    }

    fn flush_table(&mut self) {
        let Some(table) = self.table.take() else {
            return;
        };
        let first_prefix = self.base_prefix(table.anchor, false);
        let continuation_prefix = self.base_prefix(table.anchor, true);
        self.lines.extend(render_table_block(
            &table,
            first_prefix,
            continuation_prefix,
            self.width,
            self.styles.prose,
        ));
    }

    fn ensure_paragraph(&mut self, source_idx: usize) {
        if self.current_block.is_none() && self.table.is_none() {
            self.start_paragraph(source_idx);
        }
    }

    fn current_inline_style(&self) -> Style {
        let mut style = self.styles.prose;
        if self.inline.strong > 0 {
            style = style.add_modifier(Modifier::BOLD);
        }
        if self.inline.emphasis > 0 {
            style = style.add_modifier(Modifier::ITALIC);
        }
        if self.inline.strike > 0 {
            style = style.add_modifier(Modifier::CROSSED_OUT);
        }
        if self.inline.link > 0 {
            style = self.styles.link.patch(style);
        }
        style
    }

    fn current_block_len(&self) -> usize {
        self.current_block
            .as_ref()
            .map(|b| b.segments.iter().map(|s| s.text.chars().count()).sum())
            .unwrap_or(0)
    }

    fn block_prefix(
        &mut self,
        default_kind: LineKind,
        source_idx: usize,
    ) -> (Vec<Segment>, Vec<Segment>, LineKind) {
        let mut first = self.base_prefix(source_idx, false);
        let mut continuation = self.base_prefix(source_idx, true);
        let kind = if self.blockquote_level > 0 {
            LineKind::BlockQuote
        } else if let Some(item) = self.item_stack.last() {
            if item
                .marker
                .chars()
                .next()
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false)
            {
                LineKind::NumberedListItem
            } else {
                LineKind::ListItem
            }
        } else {
            default_kind
        };

        if let Some(footnote) = self.footnote_def.as_mut() {
            let prefix = if footnote.used_marker {
                " ".repeat(footnote_prefix(&footnote.label).chars().count())
            } else {
                footnote.used_marker = true;
                footnote_prefix(&footnote.label)
            };
            let style = self.styles.footnote;
            first.push(Segment {
                text: prefix,
                style,
                source_start: source_idx,
                source_end: source_idx,
            });
            continuation.push(Segment {
                text: " ".repeat(footnote_prefix(&footnote.label).chars().count()),
                style,
                source_start: source_idx,
                source_end: source_idx,
            });
        } else if let Some(item) = self.item_stack.last_mut() {
            let marker = if item.used_marker {
                " ".repeat(item.marker.chars().count())
            } else {
                item.used_marker = true;
                item.marker.clone()
            };
            let spaces = " ".repeat(item.marker.chars().count());
            let style = self.styles.prose;
            first.push(Segment {
                text: marker,
                style,
                source_start: source_idx,
                source_end: source_idx,
            });
            continuation.push(Segment {
                text: spaces,
                style,
                source_start: source_idx,
                source_end: source_idx,
            });
        }

        (first, continuation, kind)
    }

    fn base_prefix(&self, source_idx: usize, continuation_only: bool) -> Vec<Segment> {
        let mut prefix = Vec::new();
        for _ in 0..self.blockquote_level {
            prefix.push(Segment {
                text: "▌ ".to_string(),
                style: self.styles.quote,
                source_start: source_idx,
                source_end: source_idx,
            });
        }
        if continuation_only {
            for item in &self.item_stack {
                prefix.push(Segment {
                    text: " ".repeat(item.marker.chars().count()),
                    style: self.styles.prose,
                    source_start: source_idx,
                    source_end: source_idx,
                });
            }
        } else if self.item_stack.len() > 1 {
            for item in &self.item_stack[..self.item_stack.len() - 1] {
                prefix.push(Segment {
                    text: " ".repeat(item.marker.chars().count()),
                    style: self.styles.prose,
                    source_start: source_idx,
                    source_end: source_idx,
                });
            }
        }
        prefix
    }
}

fn render_wrapped_block(
    kind: LineKind,
    first_prefix: Vec<Segment>,
    continuation_prefix: Vec<Segment>,
    segments: Vec<Segment>,
    width: usize,
) -> Vec<RenderLine> {
    let body_chunks = segments_to_chars(segments);
    let mut paragraphs: Vec<Vec<StyledChar>> = vec![Vec::new()];
    for ch in body_chunks {
        if ch.ch == '\n' {
            paragraphs.push(Vec::new());
        } else {
            paragraphs.last_mut().unwrap().push(ch);
        }
    }

    let mut lines = Vec::new();
    let mut first_line = true;
    for paragraph in paragraphs {
        if paragraph.is_empty() {
            lines.push(build_line(
                kind.clone(),
                if first_line {
                    first_prefix.clone()
                } else {
                    continuation_prefix.clone()
                },
                Vec::new(),
            ));
            first_line = false;
            continue;
        }

        let mut idx = 0usize;
        while idx < paragraph.len() {
            let prefix = if first_line {
                first_prefix.clone()
            } else {
                continuation_prefix.clone()
            };
            let prefix_width = prefix_width(&prefix);
            let available = width.saturating_sub(prefix_width).max(1);
            let start = idx;
            let mut used = 0usize;
            while idx < paragraph.len() {
                let cw = UnicodeWidthChar::width(paragraph[idx].ch)
                    .unwrap_or(0)
                    .max(1);
                if used + cw > available && idx > start {
                    break;
                }
                used += cw;
                idx += 1;
            }
            lines.push(build_line(
                kind.clone(),
                prefix,
                paragraph[start..idx].to_vec(),
            ));
            first_line = false;
        }
    }

    if lines.is_empty() {
        lines.push(build_line(kind, first_prefix, Vec::new()));
    }
    lines
}

fn render_verbatim_block(
    kind: LineKind,
    first_prefix: Vec<Segment>,
    continuation_prefix: Vec<Segment>,
    segments: Vec<Segment>,
    width: usize,
) -> Vec<RenderLine> {
    let chars = segments_to_chars(segments);
    let mut chunks: Vec<Vec<StyledChar>> = vec![Vec::new()];
    for ch in chars {
        if ch.ch == '\n' {
            chunks.push(Vec::new());
        } else {
            chunks.last_mut().unwrap().push(ch);
        }
    }

    let mut lines = Vec::new();
    let mut first_line = true;
    for chunk in chunks {
        let prefix = if first_line {
            first_prefix.clone()
        } else {
            continuation_prefix.clone()
        };
        let prefix_width = prefix_width(&prefix);
        let available = width.saturating_sub(prefix_width).max(1);
        if chunk.is_empty() {
            lines.push(build_line(kind.clone(), prefix, Vec::new()));
            first_line = false;
            continue;
        }

        let mut start = 0usize;
        while start < chunk.len() {
            let mut used = 0usize;
            let mut end = start;
            while end < chunk.len() {
                let cw = UnicodeWidthChar::width(chunk[end].ch).unwrap_or(0).max(1);
                if used + cw > available && end > start {
                    break;
                }
                used += cw;
                end += 1;
            }
            let current_prefix = if first_line {
                prefix.clone()
            } else {
                continuation_prefix.clone()
            };
            lines.push(build_line(
                kind.clone(),
                current_prefix,
                chunk[start..end].to_vec(),
            ));
            first_line = false;
            start = end;
        }
    }

    lines
}

fn segments_to_chars(segments: Vec<Segment>) -> Vec<StyledChar> {
    let mut out = Vec::new();
    for segment in segments {
        let segment_chars: Vec<char> = segment.text.chars().collect();
        let span_len = segment
            .source_end
            .saturating_sub(segment.source_start)
            .max(1);
        for (i, ch) in segment_chars.into_iter().enumerate() {
            let source_idx = if ch == '\n' {
                segment.source_start.saturating_add(i.min(span_len - 1))
            } else {
                segment.source_start.saturating_add(i.min(span_len - 1))
            };
            out.push(StyledChar {
                ch,
                style: segment.style,
                source_idx,
            });
        }
    }
    out
}

fn build_line(kind: LineKind, prefix: Vec<Segment>, body: Vec<StyledChar>) -> RenderLine {
    let mut chars = Vec::new();
    for segment in prefix {
        let start = segment.source_start;
        for ch in segment.text.chars() {
            chars.push(StyledChar {
                ch,
                style: segment.style,
                source_idx: start,
            });
        }
    }
    chars.extend(body);
    RenderLine { kind, chars }
}

fn prefix_width(prefix: &[Segment]) -> usize {
    prefix
        .iter()
        .map(|s| UnicodeWidthStr::width(s.text.as_str()))
        .sum()
}

fn render_table_block(
    table: &TableBuilder,
    first_prefix: Vec<Segment>,
    continuation_prefix: Vec<Segment>,
    width: usize,
    style: Style,
) -> Vec<RenderLine> {
    if table.rows.is_empty() {
        return Vec::new();
    }

    let col_count = table_column_count(table);
    if col_count == 0 {
        return Vec::new();
    }

    let natural_widths = table_natural_widths(table, col_count);
    let prefix_budget = prefix_width(&first_prefix).max(prefix_width(&continuation_prefix));
    let frame_width = 1 + (3 * col_count);
    let available_content_width = width.saturating_sub(prefix_budget + frame_width);
    let col_widths = fit_table_widths(&natural_widths, available_content_width);

    let mut lines = Vec::new();
    let mut first_visual_line = true;
    push_table_line(
        &mut lines,
        &mut first_visual_line,
        &first_prefix,
        &continuation_prefix,
        format_table_border(&col_widths, '┌', '┬', '┐'),
        style,
        table.anchor,
    );
    for (row_idx, row) in table.rows.iter().enumerate() {
        let wrapped_cells: Vec<Vec<String>> = col_widths
            .iter()
            .enumerate()
            .map(|(idx, col_width)| {
                wrap_table_cell(
                    row.get(idx).map(|cell| cell.as_str()).unwrap_or_default(),
                    *col_width,
                )
            })
            .collect();
        let row_height = wrapped_cells.iter().map(Vec::len).max().unwrap_or(1);

        for line_idx in 0..row_height {
            let display_row = wrapped_cells
                .iter()
                .map(|cell_lines| cell_lines.get(line_idx).cloned().unwrap_or_default())
                .collect::<Vec<_>>();
            push_table_line(
                &mut lines,
                &mut first_visual_line,
                &first_prefix,
                &continuation_prefix,
                format_table_row(&display_row, &col_widths, &table.alignments),
                style,
                table.anchor,
            );
        }

        let border = if row_idx == table.rows.len() - 1 {
            format_table_border(&col_widths, '└', '┴', '┘')
        } else if row_idx == 0 && table.saw_table_head_end {
            format_table_border(&col_widths, '├', '┼', '┤')
        } else {
            format_table_border(&col_widths, '├', '┼', '┤')
        };
        push_table_line(
            &mut lines,
            &mut first_visual_line,
            &first_prefix,
            &continuation_prefix,
            border,
            style,
            table.anchor,
        );
    }

    lines
}

fn push_table_line(
    lines: &mut Vec<RenderLine>,
    first_visual_line: &mut bool,
    first_prefix: &[Segment],
    continuation_prefix: &[Segment],
    text: String,
    style: Style,
    source_idx: usize,
) {
    let prefix = if *first_visual_line {
        first_prefix.to_vec()
    } else {
        continuation_prefix.to_vec()
    };
    lines.push(build_table_render_line(prefix, text, style, source_idx));
    *first_visual_line = false;
}

fn table_column_count(table: &TableBuilder) -> usize {
    table
        .rows
        .iter()
        .map(|row| row.len())
        .max()
        .unwrap_or(0)
        .max(table.alignments.len())
}

fn table_natural_widths(table: &TableBuilder, col_count: usize) -> Vec<usize> {
    let mut widths = vec![3usize; col_count];
    for row in &table.rows {
        for (idx, cell) in row.iter().enumerate() {
            widths[idx] = widths[idx].max(UnicodeWidthStr::width(cell.as_str()));
        }
    }
    widths
}

fn fit_table_widths(natural_widths: &[usize], available_total: usize) -> Vec<usize> {
    if natural_widths.is_empty() {
        return Vec::new();
    }

    let col_count = natural_widths.len();
    let natural_total: usize = natural_widths.iter().sum();
    let target_total = available_total.max(col_count);
    if natural_total <= target_total {
        return natural_widths.to_vec();
    }

    let min_floor = if target_total >= col_count * 3 { 3 } else { 1 };
    let mut widths: Vec<usize> = natural_widths
        .iter()
        .map(|&width| width.min(min_floor).max(1))
        .collect();
    let mut remaining = target_total.saturating_sub(widths.iter().sum::<usize>());

    while remaining > 0 {
        let Some((idx, _)) = natural_widths
            .iter()
            .enumerate()
            .filter_map(|(idx, natural)| {
                let deficit = natural.saturating_sub(widths[idx]);
                (deficit > 0).then_some((idx, deficit))
            })
            .max_by_key(|(_, deficit)| *deficit)
        else {
            break;
        };

        widths[idx] += 1;
        remaining -= 1;
    }

    widths
}

fn wrap_table_cell(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    if text.trim().is_empty() {
        return vec![String::new()];
    }

    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_width = 0usize;

    for word in text.split_whitespace() {
        let chunks = chunk_text_to_width(word, width);
        let chunk_count = chunks.len();

        for (idx, chunk) in chunks.into_iter().enumerate() {
            let chunk_width = UnicodeWidthStr::width(chunk.as_str());
            let needs_space = idx == 0 && !current.is_empty();

            if needs_space && current_width + 1 + chunk_width <= width {
                current.push(' ');
                current.push_str(&chunk);
                current_width += 1 + chunk_width;
                continue;
            }

            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }

            current.push_str(&chunk);
            current_width = chunk_width;

            if idx + 1 < chunk_count {
                lines.push(std::mem::take(&mut current));
            }
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    if lines.is_empty() {
        vec![String::new()]
    } else {
        lines
    }
}

fn chunk_text_to_width(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut current_width = 0usize;

    for ch in text.chars() {
        let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0).max(1);
        if current_width + ch_width > width && !current.is_empty() {
            chunks.push(std::mem::take(&mut current));
            current_width = 0;
        }
        current.push(ch);
        current_width += ch_width;
    }

    if !current.is_empty() {
        chunks.push(current);
    }

    if chunks.is_empty() {
        vec![String::new()]
    } else {
        chunks
    }
}

fn build_table_render_line(
    prefix: Vec<Segment>,
    text: String,
    style: Style,
    source_idx: usize,
) -> RenderLine {
    build_line(
        LineKind::Prose,
        prefix,
        segments_to_chars(vec![Segment {
            text,
            style,
            source_start: source_idx,
            source_end: source_idx,
        }]),
    )
}

fn format_table_row(row: &[String], widths: &[usize], alignments: &[Alignment]) -> String {
    let mut out = String::new();
    out.push('│');
    for (idx, width) in widths.iter().enumerate() {
        let cell = row.get(idx).cloned().unwrap_or_default();
        out.push(' ');
        out.push_str(&pad_cell(
            &cell,
            *width,
            alignments.get(idx).copied().unwrap_or(Alignment::None),
        ));
        out.push(' ');
        out.push('│');
    }
    out
}

fn format_table_border(widths: &[usize], left: char, join: char, right: char) -> String {
    let mut out = String::new();
    out.push(left);
    for (idx, width) in widths.iter().enumerate() {
        out.push_str(&"─".repeat(width + 2));
        out.push(if idx + 1 == widths.len() { right } else { join });
    }
    out
}

fn pad_cell(text: &str, width: usize, alignment: Alignment) -> String {
    let text_width = UnicodeWidthStr::width(text);
    if text_width >= width {
        return text.to_string();
    }
    let pad = width - text_width;
    match alignment {
        Alignment::Right => format!("{}{}", " ".repeat(pad), text),
        Alignment::Center => {
            let left = pad / 2;
            let right = pad - left;
            format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
        }
        Alignment::Left | Alignment::None => format!("{}{}", text, " ".repeat(pad)),
    }
}

fn footnote_prefix(label: &str) -> String {
    format!("[^{}]: ", label)
}

fn byte_to_char_idx(content: &str, byte_idx: usize) -> usize {
    content[..byte_idx.min(content.len())].chars().count()
}

fn style_set(theme: Option<&crate::ui::theme::Theme>) -> StyleSet {
    if let Some(theme) = theme {
        StyleSet {
            prose: theme.text(),
            code_block: theme.keyword(),
            code_inline: theme.string(),
            header: theme.header(),
            quote: theme.text().add_modifier(Modifier::DIM),
            link: theme
                .keyword()
                .add_modifier(Modifier::UNDERLINED)
                .remove_modifier(Modifier::BOLD),
            rule: theme.keyword(),
            footnote: theme.comment(),
        }
    } else {
        StyleSet {
            prose: Style::default(),
            code_block: Style::default().add_modifier(Modifier::BOLD),
            code_inline: Style::default().add_modifier(Modifier::ITALIC),
            header: Style::default().add_modifier(Modifier::BOLD),
            quote: Style::default().add_modifier(Modifier::DIM),
            link: Style::default().add_modifier(Modifier::UNDERLINED),
            rule: Style::default().add_modifier(Modifier::DIM),
            footnote: Style::default().add_modifier(Modifier::DIM),
        }
    }
}

fn build_model(
    content: &str,
    width: usize,
    theme: Option<&crate::ui::theme::Theme>,
) -> RenderModel {
    Renderer::new(width, style_set(theme)).render(content)
}

pub fn annotate_and_wrap(text: &str, width: usize) -> Vec<(LineKind, String)> {
    build_model(text, width, None)
        .lines
        .into_iter()
        .map(|line| {
            let text = line.plain_text();
            (line.kind, text)
        })
        .collect()
}

pub fn rendered_line_count(text: &str, width: usize) -> usize {
    build_model(text, width, None).lines.len()
}

pub fn get_visual_pos(content: &str, raw_pos: usize, width: usize) -> (usize, usize) {
    if width == 0 {
        return (0, 0);
    }
    let model = build_model(content, width, None);
    for (line_idx, line) in model.lines.iter().enumerate() {
        let mut col = 0usize;
        for ch in &line.chars {
            if ch.source_idx >= raw_pos {
                return (line_idx, col);
            }
            col += UnicodeWidthChar::width(ch.ch).unwrap_or(0).max(1);
        }
    }
    if let Some(last) = model.lines.last() {
        let col = last
            .chars
            .iter()
            .map(|c| UnicodeWidthChar::width(c.ch).unwrap_or(0).max(1))
            .sum();
        (model.lines.len().saturating_sub(1), col)
    } else {
        (0, 0)
    }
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
    let model = build_model(content, width, None);
    let Some(line) = model.lines.get(visual_line) else {
        return content.chars().count();
    };

    let mut col = 0usize;
    for ch in &line.chars {
        let cw = UnicodeWidthChar::width(ch.ch).unwrap_or(0).max(1);
        if col >= visual_col || col + cw > visual_col {
            return ch.source_idx;
        }
        col += cw;
    }
    line.chars
        .last()
        .map(|c| c.source_idx)
        .unwrap_or_else(|| content.chars().count())
}

pub fn render_markdown_with_selection(
    content: &str,
    _wrapped_lines: &[String],
    _cursor: usize,
    _selection: Option<(usize, usize)>,
    _is_focused: bool,
    width: usize,
    _msg_ranges: &[(bool, usize, usize)],
    theme: &crate::ui::theme::Theme,
) -> Text<'static> {
    let model = build_model(content, width, Some(theme));
    let mut lines = Vec::with_capacity(model.lines.len());
    for line in model.lines {
        let mut spans = Vec::new();
        let mut current_style: Option<Style> = None;
        let mut current = String::new();

        for ch in line.chars {
            match current_style {
                Some(style) if style == ch.style => current.push(ch.ch),
                Some(style) => {
                    spans.push(Span::styled(std::mem::take(&mut current), style));
                    current.push(ch.ch);
                    current_style = Some(ch.style);
                }
                None => {
                    current.push(ch.ch);
                    current_style = Some(ch.style);
                }
            }
        }

        if let Some(style) = current_style {
            spans.push(Span::styled(current, style));
        } else {
            spans.push(Span::raw(String::new()));
        }
        lines.push(Line::from(spans));
    }
    Text::from(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_table_rows() {
        let lines = annotate_and_wrap("| A | B |\n| :- | -: |\n| 1 | 2 |", 120);
        let rendered: Vec<String> = lines.into_iter().map(|(_, line)| line).collect();
        assert_eq!(rendered.first().map(String::as_str), Some("┌─────┬─────┐"));
        assert!(rendered.iter().any(|line| line.contains("│ A")));
        assert!(rendered.iter().any(|line| line.contains("│ 1")));
        assert!(rendered.iter().any(|line| line == "├─────┼─────┤"));
        assert_eq!(rendered.last().map(String::as_str), Some("└─────┴─────┘"));
    }

    #[test]
    fn keeps_table_borders_when_wrapping_narrow_tables() {
        let lines = annotate_and_wrap(
            "| Long Header | Other Column |\n| --- | --- |\n| alpha beta gamma | delta epsilon zeta |",
            20,
        );
        let rendered: Vec<String> = lines.into_iter().map(|(_, line)| line).collect();
        let content_lines: Vec<&String> = rendered
            .iter()
            .filter(|line| line.starts_with('│'))
            .collect();
        let border_lines: Vec<&String> = rendered
            .iter()
            .filter(|line| matches!(line.chars().next(), Some('┌' | '├' | '└')))
            .collect();

        assert!(content_lines.len() > 3);
        assert!(content_lines.iter().all(|line| line.ends_with('│')));
        assert!(content_lines
            .iter()
            .all(|line| line.matches('│').count() == 3));
        assert!(border_lines.iter().any(|line| line.starts_with('┌')));
        assert!(border_lines.iter().any(|line| line.starts_with('├')));
        assert!(border_lines.iter().any(|line| line.starts_with('└')));
    }

    #[test]
    fn wraps_multi_column_table_cells_without_breaking_grid() {
        let lines = annotate_and_wrap(
            "| Name | Notes | Status |\n| --- | --- | --- |\n| Alpha | extremely long note value | ok |\n| Beta | short | pending |",
            28,
        );
        let rendered: Vec<String> = lines.into_iter().map(|(_, line)| line).collect();
        let content_lines: Vec<&String> = rendered
            .iter()
            .filter(|line| line.starts_with('│'))
            .collect();

        assert!(content_lines.len() > 4);
        assert!(content_lines.iter().all(|line| line.ends_with('│')));
        assert!(content_lines
            .iter()
            .all(|line| line.matches('│').count() == 4));
    }

    #[test]
    fn preserves_table_alignment_in_cells() {
        let rendered = annotate_and_wrap("| L | C | R |\n| :- | :-: | -: |\n| 1 | 2 | 3 |", 120)
            .into_iter()
            .map(|(_, line)| line)
            .collect::<Vec<_>>();

        assert!(rendered.iter().any(|line| line == "│ L   │  C  │   R │"));
        assert!(rendered.iter().any(|line| line == "│ 1   │  2  │   3 │"));
    }

    #[test]
    fn renders_tables_in_chat_transcript_shape() {
        let rendered = annotate_and_wrap("ASSISTANT:\n| A | B |\n| - | - |\n| 1 | 2 |", 120)
            .into_iter()
            .map(|(_, line)| line)
            .collect::<Vec<_>>();

        assert_eq!(rendered.first().map(String::as_str), Some("ASSISTANT:"));
        assert!(rendered.iter().any(|line| line.starts_with('┌')));
        assert!(rendered.iter().any(|line| line.starts_with("│ A")));
        assert!(rendered.iter().any(|line| line.starts_with("│ 1")));
        assert!(rendered.iter().any(|line| line.starts_with('└')));
    }

    #[test]
    fn renders_footnotes() {
        let lines = annotate_and_wrap("alpha[^1]\n\n[^1]: beta", 120);
        let rendered = lines
            .into_iter()
            .map(|(_, line)| line)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains("[^1]"));
        assert!(rendered.contains("[^1]: beta"));
    }

    #[test]
    fn renders_task_lists() {
        let lines = annotate_and_wrap("- [x] done\n- [ ] todo", 120);
        let rendered = lines
            .into_iter()
            .map(|(_, line)| line)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains("[x]"));
        assert!(rendered.contains("[ ]"));
    }
}
