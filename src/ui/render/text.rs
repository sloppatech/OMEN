use unicode_width::UnicodeWidthChar;

#[derive(Clone, Debug)]
struct WrappedInputLine {
    text: String,
    start: usize,
}

pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    for part in text.split('\n') {
        if part.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current_line = String::new();
        let mut current_width = 0;
        for c in part.chars() {
            let char_width = UnicodeWidthChar::width(c).unwrap_or(0);
            if current_width + char_width > width && !current_line.is_empty() {
                lines.push(current_line);
                current_line = String::new();
                current_width = 0;
            }
            current_line.push(c);
            current_width += char_width;
        }
        lines.push(current_line);
    }
    lines
}

pub fn get_visual_pos(text: &str, cursor: usize, width: usize) -> (usize, usize) {
    if width == 0 {
        return (0, 0);
    }
    let mut v_line = 0usize;
    let mut v_col = 0usize;
    let mut char_count = 0usize;
    for part in text.split('\n') {
        let mut current_width = 0usize;
        for c in part.chars() {
            let char_width = UnicodeWidthChar::width(c).unwrap_or(0);
            if current_width + char_width > width && current_width > 0 {
                v_line += 1;
                v_col = 0;
                current_width = 0;
            }
            if char_count == cursor {
                return (v_line, v_col);
            }
            char_count += 1;
            v_col += 1;
            current_width += char_width;
        }
        if char_count == cursor {
            return (v_line, v_col);
        }
        // newline separator
        char_count += 1;
        v_line += 1;
        v_col = 0;
    }
    (v_line, v_col)
}

/// Word-boundary wrapping that mirrors ratatui's `Wrap { trim: false }` behaviour.
/// Used for cursor-position calculation in the input widget.
///
/// Each `\n` starts a new paragraph. Within a paragraph, whole words are kept
/// together; lines wrap at the last word that fits within `width`. A word longer
/// than `width` is broken at the character boundary as a fallback.
pub fn wrap_words(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut result = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            result.push(String::new());
            continue;
        }
        let mut line = String::new();
        let mut line_w = 0usize;
        // Pending word token (non-space chars)
        let mut word = String::new();
        let mut word_w = 0usize;
        // Pending space token between words
        let mut space = String::new();
        let mut space_w = 0usize;

        for c in paragraph.chars() {
            let cw = UnicodeWidthChar::width(c).unwrap_or(0);
            if c == ' ' || c == '\t' {
                // Flush the pending word first
                if !word.is_empty() {
                    flush_word(
                        &mut line,
                        &mut line_w,
                        &mut space,
                        &mut space_w,
                        &mut word,
                        word_w,
                        width,
                        &mut result,
                    );
                    word.clear();
                    word_w = 0;
                    space.clear();
                    space_w = 0;
                }
                space.push(c);
                space_w += cw;
            } else {
                word.push(c);
                word_w += cw;
            }
        }
        // Flush any trailing word
        if !word.is_empty() {
            flush_word(
                &mut line,
                &mut line_w,
                &mut space,
                &mut space_w,
                &mut word,
                word_w,
                width,
                &mut result,
            );
        } else if !space.is_empty() {
            // Trailing spaces with no following word (e.g. buffer ends with a space).
            // Append them to the current line so the cursor lands in the right column.
            line.push_str(&space);
            // line_w not needed past this point
        }
        result.push(line);
    }
    result
}

/// Helper: attempt to append space+word to current line. If they don't fit,
/// start a new line. Falls back to char-wrapping for words longer than width.
fn flush_word(
    line: &mut String,
    line_w: &mut usize,
    space: &mut String,
    space_w: &mut usize,
    word: &str,
    word_w: usize,
    width: usize,
    result: &mut Vec<String>,
) {
    if line.is_empty() {
        // First token on this line: don't prepend space, char-wrap if needed
        append_fragment(line, line_w, word, width, result);
    } else if *line_w + *space_w + word_w <= width {
        // Fits on current line with its leading space
        line.push_str(space);
        *line_w += *space_w;
        append_fragment(line, line_w, word, width, result);
    } else {
        // Word doesn't fit. Preserve the space that caused the wrap instead of
        // dropping it, so rendered text and cursor math stay in sync.
        let keep_space_on_current_line = !space.is_empty() && *line_w + *space_w <= width;
        if keep_space_on_current_line {
            line.push_str(space);
            *line_w += *space_w;
        }
        result.push(std::mem::take(line));
        *line_w = 0;
        if !keep_space_on_current_line && !space.is_empty() {
            append_fragment(line, line_w, space, width, result);
        }
        append_fragment(line, line_w, word, width, result);
    }
    space.clear();
    *space_w = 0;
}

/// Append `fragment` to `line`, character-wrapping when it exceeds `width`.
fn append_fragment(
    line: &mut String,
    line_w: &mut usize,
    fragment: &str,
    width: usize,
    result: &mut Vec<String>,
) {
    for c in fragment.chars() {
        let cw = UnicodeWidthChar::width(c).unwrap_or(0).max(1);
        if *line_w + cw > width && !line.is_empty() {
            result.push(std::mem::take(line));
            *line_w = 0;
        }
        line.push(c);
        *line_w += cw;
    }
}

fn wrapped_input_lines(text: &str, width: usize) -> Vec<WrappedInputLine> {
    if width == 0 {
        return vec![WrappedInputLine {
            text: text.to_string(),
            start: 0,
        }];
    }

    let paragraphs: Vec<&str> = text.split('\n').collect();
    let mut lines = Vec::new();
    let mut cursor_offset = 0usize;

    for (idx, paragraph) in paragraphs.iter().enumerate() {
        let wrapped = wrap_words(paragraph, width);
        let mut paragraph_offset = 0usize;

        for text in wrapped {
            lines.push(WrappedInputLine {
                start: cursor_offset + paragraph_offset,
                text: text.clone(),
            });
            paragraph_offset += text.chars().count();
        }

        cursor_offset += paragraph.chars().count();
        if idx + 1 < paragraphs.len() {
            cursor_offset += 1;
        }
    }

    if lines.is_empty() {
        lines.push(WrappedInputLine {
            text: String::new(),
            start: 0,
        });
    }

    lines
}

pub fn wrap_input_lines(text: &str, width: usize) -> Vec<String> {
    wrapped_input_lines(text, width)
        .into_iter()
        .map(|line| line.text)
        .collect()
}

pub fn get_input_visual_pos(text: &str, cursor_char: usize, width: usize) -> (usize, usize) {
    if width == 0 {
        return (0, 0);
    }

    let lines = wrapped_input_lines(text, width);
    for (line_idx, line) in lines.iter().enumerate() {
        let line_len = line.text.chars().count();
        let line_end = line.start + line_len;
        if cursor_char <= line_end {
            let take = cursor_char.saturating_sub(line.start).min(line_len);
            let visual_col = line.text.chars().take(take).fold(0usize, |acc, ch| {
                acc + UnicodeWidthChar::width(ch).unwrap_or(0).max(1)
            });
            return (line_idx, visual_col.min(width.saturating_sub(1)));
        }
    }

    let last = lines.last().unwrap();
    let visual_col = last.text.chars().fold(0usize, |acc, ch| {
        acc + UnicodeWidthChar::width(ch).unwrap_or(0).max(1)
    });
    (
        lines.len().saturating_sub(1),
        visual_col.min(width.saturating_sub(1)),
    )
}

pub fn get_input_raw_pos_from_visual(
    text: &str,
    visual_line: usize,
    visual_col: usize,
    width: usize,
) -> usize {
    if width == 0 {
        return 0;
    }

    let lines = wrapped_input_lines(text, width);
    let Some(line) = lines.get(visual_line) else {
        return text.chars().count();
    };

    let mut col = 0usize;
    let mut consumed = 0usize;
    for ch in line.text.chars() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0).max(1);
        if col >= visual_col || col + cw > visual_col {
            return line.start + consumed;
        }
        col += cw;
        consumed += 1;
    }

    line.start + line.text.chars().count()
}

/// Compute the visual (line, col) of a character index in word-wrapped text.
///
/// This shares the same wrapping model as the input widget so cursor placement
/// and text rendering stay aligned.
pub fn get_word_wrap_visual_pos(text: &str, cursor_char: usize, width: usize) -> (usize, usize) {
    get_input_visual_pos(text, cursor_char, width)
}

pub fn calculate_input_height(input_buffer: &str, width: u16) -> u16 {
    if width < 4 {
        return 3;
    }
    let inner_width = (width - 2) as usize;
    let total_lines = wrap_input_lines(input_buffer, inner_width).len() as u16;
    (total_lines + 2).min(15).max(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_space_that_forces_input_wrap() {
        assert_eq!(
            wrap_input_lines("hello world", 10),
            vec!["hello ".to_string(), "world".to_string()]
        );
    }

    #[test]
    fn visual_and_raw_positions_round_trip_across_wrapped_space() {
        let text = "hello world";
        let (line, col) = get_input_visual_pos(text, 6, 10);
        assert_eq!((line, col), (0, 6));
        assert_eq!(get_input_raw_pos_from_visual(text, line, col, 10), 6);

        let (line, col) = get_input_visual_pos(text, text.chars().count(), 10);
        assert_eq!((line, col), (1, 5));
        assert_eq!(
            get_input_raw_pos_from_visual(text, line, col, 10),
            text.chars().count()
        );
    }

    #[test]
    fn input_height_uses_actual_wrapped_line_count() {
        assert_eq!(calculate_input_height("abcdefghij", 12), 3);
    }
}
