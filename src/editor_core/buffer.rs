use super::*;

impl EditorBuffer {
    pub fn from_text(text: &str) -> Self {
        let mut lines = text
            .split('\n')
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }

        Self {
            lines,
            cursor: Cursor::default(),
            extra_cursors: Vec::new(),
            scroll_x: 0,
            scroll_y: 0,
            pending_group: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn to_text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn perform_action(
        &mut self,
        action: BufferAction,
        context: ActionContext,
    ) -> BufferActionResult {
        match action {
            BufferAction::Edit(event) => match self.execute_event(event) {
                EditOutcome::Unchanged => BufferActionResult::Unchanged,
                _ => BufferActionResult::Changed,
            },
            BufferAction::Navigate(action) => {
                self.execute_navigation(action, context);
                BufferActionResult::Changed
            }
            BufferAction::Undo => {
                self.undo();
                BufferActionResult::Changed
            }
            BufferAction::Redo => {
                self.redo();
                BufferActionResult::Changed
            }
        }
    }

    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection_range()?;
        Some(self.text_in_range(start, end))
    }

    pub fn cursor_position(&self) -> Position {
        Position {
            x: self.cursor.x,
            y: self.cursor.y,
        }
    }

    pub fn line_len(&self, y: usize) -> usize {
        grapheme_count(&self.lines[y])
    }

    pub fn selection_range(&self) -> Option<(Position, Position)> {
        let anchor = self.cursor.selection_anchor?;
        let cursor = self.cursor_position();
        if anchor == cursor {
            None
        } else if anchor <= cursor {
            Some((anchor, cursor))
        } else {
            Some((cursor, anchor))
        }
    }

    pub fn visible_lines(&self, height: usize, width: usize) -> Vec<VisibleLine> {
        let rows = self.visual_rows(width);
        let secondary_positions = self
            .extra_cursors
            .iter()
            .map(|cursor| Position {
                x: cursor.x,
                y: cursor.y,
            })
            .collect::<Vec<_>>();

        rows.into_iter()
            .skip(self.scroll_y)
            .take(height)
            .map(|row| {
                let line = &self.lines[row.line_index];
                let graphemes = line.graphemes(true).collect::<Vec<_>>();
                let slice = graphemes[row.start..row.end].concat();
                let selection = self
                    .selection_range()
                    .and_then(|(start, end)| wrapped_selection(&row, start, end));
                let secondary_cursor_columns = secondary_positions
                    .iter()
                    .filter(|position| position.y == row.line_index)
                    .filter_map(|position| {
                        if position.x >= row.start && position.x <= row.end {
                            Some(position.x - row.start)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();

                VisibleLine {
                    text: slice,
                    selection,
                    secondary_cursor_columns,
                }
            })
            .collect()
    }

    pub fn cursor_visual_position(&self, width: usize) -> (usize, usize) {
        let rows = self.visual_rows(width.max(8));
        for (index, row) in rows.iter().enumerate() {
            if row.line_index == self.cursor.y
                && self.cursor.x >= row.start
                && self.cursor.x <= row.end
            {
                return (index, self.cursor.x.saturating_sub(row.start));
            }
        }
        let row_index = self.visual_row_index(width.max(8), self.cursor_position());
        (row_index, self.cursor.x)
    }

    pub fn move_left(&mut self, selecting: bool) {
        self.flush_pending_group();
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            move_left_cursor(buffer, cursor);
        });
        self.finish_selection(selecting);
    }

    pub fn move_right(&mut self, selecting: bool) {
        self.flush_pending_group();
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            move_right_cursor(buffer, cursor);
        });
        self.finish_selection(selecting);
    }

    pub fn move_up(&mut self, selecting: bool, width: usize) {
        self.flush_pending_group();
        if selecting && self.cursor.y == 0 {
            let line_len = self.line_len(0);
            self.cursor.selection_anchor = Some(Position { x: 0, y: 0 });
            self.cursor.x = line_len;
            self.cursor.desired_x = self.cursor.x;
            return;
        }
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            move_vertical_cursor(buffer, cursor, width, -1);
        });
        self.finish_selection(selecting);
    }

    pub fn move_down(&mut self, selecting: bool, width: usize) {
        self.flush_pending_group();
        if selecting && self.cursor.y + 1 >= self.lines.len() {
            let last = self.lines.len().saturating_sub(1);
            let line_len = self.line_len(last);
            self.cursor.selection_anchor = Some(Position { x: 0, y: last });
            self.cursor.x = line_len;
            self.cursor.desired_x = self.cursor.x;
            return;
        }
        if !selecting && self.lines.len() > 0 {
            let rows = self.visual_rows(width.max(8));
            let row_index = self.visual_row_index(width.max(8), self.cursor_position());
            if let Some(row) = rows.get(row_index) {
                if row.line_index == self.cursor.y
                    && row.end > self.cursor.x
                    && row.end < self.line_len(self.cursor.y)
                {
                    self.cursor.x = row.end;
                    self.cursor.desired_x = self.cursor.x;
                    return;
                }
            }
        }
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            move_vertical_cursor(buffer, cursor, width, 1);
        });
        self.finish_selection(selecting);
    }

    pub fn move_line_start(&mut self, selecting: bool) {
        self.flush_pending_group();
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            let indent = leading_indent_width(&buffer.lines[cursor.y]);
            cursor.x = if cursor.x == indent { 0 } else { indent };
            cursor.desired_x = cursor.x;
        });
        self.finish_selection(selecting);
    }

    pub fn move_line_end(&mut self, selecting: bool) {
        self.flush_pending_group();
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            cursor.x = buffer.line_len(cursor.y);
            cursor.desired_x = cursor.x;
        });
        self.finish_selection(selecting);
    }

    pub fn page_up(&mut self, selecting: bool, page: usize, width: usize) {
        self.flush_pending_group();
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            for _ in 0..page {
                move_vertical_cursor(buffer, cursor, width, -1);
            }
        });
        self.finish_selection(selecting);
    }

    pub fn page_down(&mut self, selecting: bool, page: usize, width: usize) {
        self.flush_pending_group();
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            for _ in 0..page {
                move_vertical_cursor(buffer, cursor, width, 1);
            }
        });
        self.finish_selection(selecting);
    }

    pub fn move_word_left(&mut self, selecting: bool) {
        self.flush_pending_group();
        self.move_word_left_internal(selecting);
    }

    pub fn move_word_right(&mut self, selecting: bool) {
        self.flush_pending_group();
        self.move_word_right_internal(selecting);
    }

    pub fn copy_line_text(&self) -> String {
        let line = self.lines[self.cursor.y].clone();
        if self.cursor.y + 1 < self.lines.len() {
            format!("{line}\n")
        } else {
            line
        }
    }

    pub fn undo(&mut self) -> bool {
        self.flush_pending_group();
        let Some(edit) = self.undo_stack.pop() else {
            return false;
        };
        self.apply_delta(&edit.inverse);
        self.cursor = edit.before_cursor.clone();
        self.extra_cursors = edit.before_extra_cursors.clone();
        self.redo_stack.push(edit);
        true
    }

    pub fn redo(&mut self) -> bool {
        self.flush_pending_group();
        let Some(edit) = self.redo_stack.pop() else {
            return false;
        };
        self.apply_delta(&edit.delta);
        self.cursor = edit.after_cursor.clone();
        self.extra_cursors = edit.after_extra_cursors.clone();
        self.undo_stack.push(edit);
        true
    }

    pub fn ensure_cursor_visible(&mut self, width: usize, height: usize) {
        let width = width.max(8);
        let rows = self.visual_rows(width);
        let cursor_row = self.visual_row_index(width, self.cursor_position());
        if cursor_row < self.scroll_y {
            self.scroll_y = cursor_row;
        } else if cursor_row >= self.scroll_y + height {
            self.scroll_y = cursor_row.saturating_sub(height.saturating_sub(1));
        }

        if self.scroll_y > rows.len().saturating_sub(1) {
            self.scroll_y = rows.len().saturating_sub(1);
        }
        self.scroll_x = 0;
    }

    fn begin_selection(&mut self, selecting: bool) {
        if selecting {
            let current = self.cursor_position();
            self.cursor.selection_anchor.get_or_insert(current);
        }
    }

    fn finish_selection(&mut self, selecting: bool) {
        if !selecting {
            self.cursor.selection_anchor = None;
        }
    }

    fn delete_selection_if_any(&mut self) -> bool {
        let Some((start, end)) = self.selection_range() else {
            return false;
        };

        if start.y == end.y {
            let line = &mut self.lines[start.y];
            let start_byte = grapheme_byte_index(line, start.x);
            let end_byte = grapheme_byte_index(line, end.x);
            line.replace_range(start_byte..end_byte, "");
        } else {
            let prefix = self.lines[start.y]
                .graphemes(true)
                .take(start.x)
                .collect::<String>();
            let suffix = self.lines[end.y]
                .graphemes(true)
                .skip(end.x)
                .collect::<String>();
            self.lines
                .splice(start.y..=end.y, [format!("{prefix}{suffix}")]);
        }

        self.cursor.x = start.x;
        self.cursor.y = start.y;
        self.cursor.desired_x = self.cursor.x;
        self.cursor.selection_anchor = None;
        self.extra_cursors.clear();
        true
    }

    fn execute_event(&mut self, event: EditEvent) -> EditOutcome {
        match event {
            EditEvent::InsertChar(ch) => self.do_insert_char(ch),
            EditEvent::InsertTab(size) => self.do_insert_tab(size),
            EditEvent::InsertNewline => self.do_insert_newline(),
            EditEvent::Backspace => self.do_backspace(),
            EditEvent::Delete => self.do_delete(),
            EditEvent::DeleteWordLeft => self.do_delete_word_left(),
            EditEvent::DeleteWordRight => self.do_delete_word_right(),
            EditEvent::ReplaceSelectionOrInsert(text) => self.do_replace_selection_or_insert(&text),
            EditEvent::ReplaceAll { query, replacement } => {
                self.do_replace_all(&query, &replacement)
            }
            EditEvent::CutLine => self.do_cut_line(),
        }
    }

    fn execute_navigation(&mut self, action: NavigationAction, context: ActionContext) {
        match action {
            NavigationAction::MoveLeft { selecting } => self.move_left(selecting),
            NavigationAction::MoveRight { selecting } => self.move_right(selecting),
            NavigationAction::MoveUp { selecting } => self.move_up(selecting, context.wrap_width),
            NavigationAction::MoveDown { selecting } => {
                self.move_down(selecting, context.wrap_width)
            }
            NavigationAction::WordLeft { selecting } => self.move_word_left(selecting),
            NavigationAction::WordRight { selecting } => self.move_word_right(selecting),
            NavigationAction::LineStart { selecting } => self.move_line_start(selecting),
            NavigationAction::LineEnd { selecting } => self.move_line_end(selecting),
            NavigationAction::PageUp { selecting } => {
                self.page_up(selecting, context.page_height, context.wrap_width)
            }
            NavigationAction::PageDown { selecting } => {
                self.page_down(selecting, context.page_height, context.wrap_width)
            }
        }
    }

    fn do_insert_char(&mut self, ch: char) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Insert);
        self.delete_selection_if_any();
        let positions = self.cursor_targets_desc();
        for kind in positions {
            let line = &mut self.lines[kind.y];
            let byte_index = grapheme_byte_index(line, kind.x);
            line.insert(byte_index, ch);
        }
        apply_to_all_cursors(self, |_buffer, cursor| {
            cursor.x += 1;
            cursor.desired_x = cursor.x;
        });
        self.finish_edit(EditKind::Insert, had_pending);
        EditOutcome::Changed
    }

    fn do_insert_tab(&mut self, size: usize) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Insert);
        self.delete_selection_if_any();
        let tab = " ".repeat(size.max(1));
        let positions = self.cursor_targets_desc();
        replace_at_positions(&mut self.lines, &positions, &tab);
        apply_to_all_cursors(self, |_buffer, cursor| {
            cursor.x += grapheme_count(&tab);
            cursor.desired_x = cursor.x;
        });
        self.finish_edit(EditKind::Insert, had_pending);
        EditOutcome::Changed
    }

    fn do_insert_newline(&mut self) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Structural);
        self.delete_selection_if_any();
        let targets = self.cursor_targets_desc();
        for target in targets {
            let line = &mut self.lines[target.y];
            let byte_index = grapheme_byte_index(line, target.x);
            let remainder = line.split_off(byte_index);
            let indent = leading_indent(&self.lines[target.y]);
            self.lines
                .insert(target.y + 1, format!("{indent}{remainder}"));
        }
        apply_to_all_cursors(self, |buffer, cursor| {
            let indent = leading_indent(&buffer.lines[cursor.y]);
            cursor.y += 1;
            cursor.x = grapheme_count(&indent);
            cursor.desired_x = cursor.x;
        });
        self.finish_edit(EditKind::Structural, had_pending);
        EditOutcome::Changed
    }

    fn do_backspace(&mut self) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Delete);
        if self.delete_selection_if_any() {
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Changed;
        }

        let targets = self.cursor_targets_desc();
        if targets.iter().all(|target| target.x == 0 && target.y == 0) {
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Unchanged;
        }

        for target in targets {
            if target.x > 0 {
                let line = &mut self.lines[target.y];
                let end = grapheme_byte_index(line, target.x);
                let start = grapheme_byte_index(line, target.x - 1);
                line.replace_range(start..end, "");
            } else if target.y > 0 {
                let current = self.lines.remove(target.y);
                self.lines[target.y - 1].push_str(&current);
            }
        }

        apply_to_all_cursors(self, |buffer, cursor| {
            if cursor.x > 0 {
                cursor.x -= 1;
            } else if cursor.y > 0 {
                cursor.y -= 1;
                cursor.x = buffer.line_len(cursor.y);
            }
            cursor.desired_x = cursor.x;
        });
        self.finish_edit(EditKind::Delete, had_pending);
        EditOutcome::Changed
    }

    fn do_delete(&mut self) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Delete);
        if self.delete_selection_if_any() {
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Changed;
        }

        let targets = self.cursor_targets_desc();
        let mut changed = false;
        for target in targets {
            if target.x < self.line_len(target.y) {
                let line = &mut self.lines[target.y];
                let start = grapheme_byte_index(line, target.x);
                let end = grapheme_byte_index(line, target.x + 1);
                line.replace_range(start..end, "");
                changed = true;
            } else if target.y + 1 < self.lines.len() {
                let next = self.lines.remove(target.y + 1);
                self.lines[target.y].push_str(&next);
                changed = true;
            }
        }
        self.finish_edit(EditKind::Delete, had_pending);
        if changed {
            EditOutcome::Changed
        } else {
            EditOutcome::Unchanged
        }
    }

    fn do_delete_word_left(&mut self) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Delete);
        if self.delete_selection_if_any() {
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Changed;
        }
        self.move_word_left_internal(true);
        if self.selection_range().is_some() {
            self.delete_selection_if_any();
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Changed;
        }
        self.finish_edit(EditKind::Delete, had_pending);
        EditOutcome::Unchanged
    }

    fn do_delete_word_right(&mut self) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Delete);
        if self.delete_selection_if_any() {
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Changed;
        }
        let anchor = self.cursor_position();
        self.move_word_right_internal(true);
        self.cursor.selection_anchor = Some(anchor);
        if self.selection_range().is_some() {
            self.delete_selection_if_any();
            self.finish_edit(EditKind::Delete, had_pending);
            return EditOutcome::Changed;
        }
        self.finish_edit(EditKind::Delete, had_pending);
        EditOutcome::Unchanged
    }

    fn do_cut_line(&mut self) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Structural);
        let _line = self.copy_line_text();
        if self.lines.len() == 1 {
            self.lines[0].clear();
            self.cursor.x = 0;
            self.cursor.y = 0;
        } else {
            self.lines.remove(self.cursor.y);
            if self.cursor.y >= self.lines.len() {
                self.cursor.y = self.lines.len() - 1;
            }
            self.cursor.x = 0;
        }
        self.extra_cursors.clear();
        self.cursor.desired_x = self.cursor.x;
        self.cursor.selection_anchor = None;
        self.finish_edit(EditKind::Structural, had_pending);
        EditOutcome::Changed
    }

    fn do_replace_selection_or_insert(&mut self, text: &str) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Insert);
        self.delete_selection_if_any();
        let target = self.cursor_position();
        replace_at_positions(&mut self.lines, &[target], text);
        let end = end_position_after_insert(&self.lines, target, text);
        self.cursor.x = end.x;
        self.cursor.y = end.y;
        self.cursor.desired_x = self.cursor.x;
        self.finish_edit(EditKind::Insert, had_pending);
        EditOutcome::Changed
    }

    fn do_replace_all(&mut self, query: &str, replacement: &str) -> EditOutcome {
        let had_pending = self.begin_edit(EditKind::Structural);
        if query.is_empty() {
            self.finish_edit(EditKind::Structural, had_pending);
            return EditOutcome::Unchanged;
        }
        let before = self.to_text();
        let after = before.replace(query, replacement);
        if before == after {
            self.finish_edit(EditKind::Structural, had_pending);
            return EditOutcome::Unchanged;
        }
        self.lines = lines_from_text(&after);
        self.cursor = Cursor::default();
        self.extra_cursors.clear();
        self.finish_edit(EditKind::Structural, had_pending);
        EditOutcome::Changed
    }

    fn begin_edit(&mut self, kind: EditKind) -> bool {
        let had_pending = self.pending_group.is_some();
        let now = Instant::now();
        let should_start_new_group = match &self.pending_group {
            Some(group) => {
                group.kind != kind
                    || kind == EditKind::Structural
                    || now.duration_since(group.timestamp) > UNDO_GROUP_THRESHOLD
            }
            None => true,
        };

        if should_start_new_group {
            self.flush_pending_group();
            self.pending_group = Some(PendingEditGroup {
                before_text: self.to_text(),
                before_cursor: self.cursor.clone(),
                before_extra_cursors: self.extra_cursors.clone(),
                kind,
                timestamp: now,
            });
        } else if let Some(group) = &mut self.pending_group {
            group.timestamp = now;
        }

        had_pending
    }

    fn finish_edit(&mut self, kind: EditKind, had_pending: bool) {
        let changed = self
            .pending_group
            .as_ref()
            .is_some_and(|group| group.before_text != self.to_text());

        if !changed && !had_pending {
            self.pending_group = None;
            return;
        }

        if kind == EditKind::Structural {
            self.flush_pending_group();
        } else if let Some(group) = &mut self.pending_group {
            group.timestamp = Instant::now();
        }
    }

    fn flush_pending_group(&mut self) {
        let Some(group) = self.pending_group.take() else {
            return;
        };

        let after_text = self.to_text();
        if group.before_text == after_text {
            return;
        }

        let before_lines = lines_from_text(&group.before_text);
        let after_lines = lines_from_text(&after_text);
        let delta = compute_text_delta(&group.before_text, &after_text, &before_lines);
        let inverse = compute_text_delta(&after_text, &group.before_text, &after_lines);
        self.undo_stack.push(EditRecord {
            delta,
            inverse,
            before_cursor: group.before_cursor,
            before_extra_cursors: group.before_extra_cursors,
            after_cursor: self.cursor.clone(),
            after_extra_cursors: self.extra_cursors.clone(),
        });
        self.redo_stack.clear();
    }

    fn apply_delta(&mut self, delta: &TextDelta) {
        let mut text = self.to_text();
        let start = grapheme_byte_index(&text, flatten_index(&self.lines, delta.start));
        let end_position =
            advance_position(&self.lines, delta.start, grapheme_count(&delta.deleted));
        let end = grapheme_byte_index(&text, flatten_index(&self.lines, end_position));
        text.replace_range(start..end, &delta.inserted);
        self.lines = lines_from_text(&text);
    }

    fn move_word_left_internal(&mut self, selecting: bool) {
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            let mut flat = flatten_index(&buffer.lines, cursor_position(cursor));
            let chars = buffer.to_text().chars().collect::<Vec<_>>();
            while flat > 0 && chars[flat - 1].is_whitespace() {
                flat -= 1;
            }
            while flat > 0 && is_word_char(chars[flat - 1]) {
                flat -= 1;
            }
            let position = expand_index(&buffer.lines, flat);
            cursor.x = position.x;
            cursor.y = position.y;
            cursor.desired_x = cursor.x;
        });
        self.finish_selection(selecting);
    }

    fn move_word_right_internal(&mut self, selecting: bool) {
        self.begin_selection(selecting);
        apply_to_all_cursors(self, |buffer, cursor| {
            let mut flat = flatten_index(&buffer.lines, cursor_position(cursor));
            let chars = buffer.to_text().chars().collect::<Vec<_>>();
            while flat < chars.len() && chars[flat].is_whitespace() {
                flat += 1;
            }
            while flat < chars.len() && is_word_char(chars[flat]) {
                flat += 1;
            }
            let position = expand_index(&buffer.lines, flat);
            cursor.x = position.x;
            cursor.y = position.y;
            cursor.desired_x = cursor.x;
        });
        self.finish_selection(selecting);
    }

    fn visual_rows(&self, width: usize) -> Vec<VisualRow> {
        let width = width.max(8);
        let mut rows = Vec::new();
        for (line_index, line) in self.lines.iter().enumerate() {
            let segments = wrap_segments(line, width);
            for (start, end) in segments {
                rows.push(VisualRow {
                    line_index,
                    start,
                    end,
                });
            }
        }
        if rows.is_empty() {
            rows.push(VisualRow {
                line_index: 0,
                start: 0,
                end: 0,
            });
        }
        rows
    }

    fn visual_row_index(&self, width: usize, position: Position) -> usize {
        let mut offset = 0;
        for (line_index, line) in self.lines.iter().enumerate() {
            let segments = wrap_segments(line, width.max(8));
            if line_index == position.y {
                for (row_index, (start, end)) in segments.iter().enumerate() {
                    if position.x >= *start && position.x <= *end {
                        return offset + row_index;
                    }
                }
                return offset;
            }
            offset += segments.len();
        }
        offset
    }

    fn cursor_targets_desc(&self) -> Vec<Position> {
        let mut targets = vec![self.cursor_position()];
        targets.extend(self.extra_cursors.iter().map(cursor_position));
        targets.sort_by(|a, b| b.cmp(a));
        targets.dedup();
        targets
    }

    fn text_in_range(&self, start: Position, end: Position) -> String {
        if start.y == end.y {
            return self.lines[start.y]
                .graphemes(true)
                .skip(start.x)
                .take(end.x.saturating_sub(start.x))
                .collect();
        }

        let mut out = String::new();
        out.push_str(
            &self.lines[start.y]
                .graphemes(true)
                .skip(start.x)
                .collect::<String>(),
        );
        out.push('\n');

        for line in (start.y + 1)..end.y {
            out.push_str(&self.lines[line]);
            out.push('\n');
        }

        out.push_str(
            &self.lines[end.y]
                .graphemes(true)
                .take(end.x)
                .collect::<String>(),
        );
        out
    }
}

fn wrapped_selection(row: &VisualRow, start: Position, end: Position) -> Option<(usize, usize)> {
    if row.line_index < start.y || row.line_index > end.y {
        return None;
    }

    let raw_start = if row.line_index == start.y {
        start.x.max(row.start)
    } else {
        row.start
    };
    let raw_end = if row.line_index == end.y {
        end.x.min(row.end)
    } else {
        row.end
    };

    if raw_end < raw_start {
        return None;
    }

    Some((raw_start - row.start, raw_end - row.start))
}

fn wrap_segments(line: &str, width: usize) -> Vec<(usize, usize)> {
    let graphemes = line.graphemes(true).collect::<Vec<_>>();
    if graphemes.is_empty() {
        return vec![(0, 0)];
    }

    let mut out = Vec::new();
    let mut start = 0;
    while start < graphemes.len() {
        let remaining = graphemes.len() - start;
        if remaining <= width {
            out.push((start, graphemes.len()));
            break;
        }

        let window_end = (start + width).min(graphemes.len());
        let mut break_at = None;
        for idx in (start..window_end).rev() {
            if graphemes[idx].chars().all(char::is_whitespace) {
                break_at = Some(idx);
                break;
            }
        }

        let end = if let Some(ws) = break_at {
            ws
        } else {
            let mut next_ws = None;
            for idx in window_end..graphemes.len() {
                if graphemes[idx].chars().all(char::is_whitespace) {
                    next_ws = Some(idx);
                    break;
                }
            }
            next_ws.unwrap_or(graphemes.len())
        };

        let end = end.max(start + 1);
        out.push((start, end));

        let mut next_start = end;
        while next_start < graphemes.len() && graphemes[next_start].chars().all(char::is_whitespace)
        {
            next_start += 1;
        }
        start = next_start;
    }
    out
}

fn apply_to_all_cursors(buffer: &mut EditorBuffer, mut f: impl FnMut(&EditorBuffer, &mut Cursor)) {
    let snapshot = EditorBuffer {
        lines: buffer.lines.clone(),
        cursor: buffer.cursor.clone(),
        extra_cursors: buffer.extra_cursors.clone(),
        scroll_x: buffer.scroll_x,
        scroll_y: buffer.scroll_y,
        pending_group: None,
        undo_stack: Vec::new(),
        redo_stack: Vec::new(),
    };
    f(&snapshot, &mut buffer.cursor);
    for cursor in &mut buffer.extra_cursors {
        f(&snapshot, cursor);
    }
}

fn cursor_position(cursor: &Cursor) -> Position {
    Position {
        x: cursor.x,
        y: cursor.y,
    }
}

fn move_left_cursor(buffer: &EditorBuffer, cursor: &mut Cursor) {
    if cursor.x > 0 {
        cursor.x -= 1;
    } else if cursor.y > 0 {
        cursor.y -= 1;
        cursor.x = buffer.line_len(cursor.y);
    }
    cursor.desired_x = cursor.x;
}

fn move_right_cursor(buffer: &EditorBuffer, cursor: &mut Cursor) {
    if cursor.x < buffer.line_len(cursor.y) {
        cursor.x += 1;
    } else if cursor.y + 1 < buffer.lines.len() {
        cursor.y += 1;
        cursor.x = 0;
    }
    cursor.desired_x = cursor.x;
}

fn move_vertical_cursor(buffer: &EditorBuffer, cursor: &mut Cursor, width: usize, delta: isize) {
    let rows = buffer.visual_rows(width.max(8));
    let current_row = buffer.visual_row_index(width.max(8), cursor_position(cursor));
    let target_row = if delta < 0 {
        current_row.saturating_sub(delta.unsigned_abs())
    } else {
        (current_row + delta as usize).min(rows.len().saturating_sub(1))
    };
    let row = rows[target_row];
    let column = cursor.desired_x.min(row.end.saturating_sub(row.start));
    cursor.y = row.line_index;
    cursor.x = row.start + column;
    cursor.desired_x = column;
}

fn flatten_index(lines: &[String], position: Position) -> usize {
    let mut total = 0;
    for (line_index, line) in lines.iter().enumerate() {
        if line_index == position.y {
            return total + position.x;
        }
        total += grapheme_count(line) + 1;
    }
    total
}

fn expand_index(lines: &[String], target: usize) -> Position {
    let mut remaining = target;
    for (line_index, line) in lines.iter().enumerate() {
        let len = grapheme_count(line);
        if remaining <= len {
            return Position {
                x: remaining,
                y: line_index,
            };
        }
        remaining = remaining.saturating_sub(len + 1);
    }
    Position {
        y: lines.len().saturating_sub(1),
        x: grapheme_count(lines.last().map(String::as_str).unwrap_or("")),
    }
}

fn advance_position(lines: &[String], start: Position, grapheme_delta: usize) -> Position {
    expand_index(lines, flatten_index(lines, start) + grapheme_delta)
}

fn lines_from_text(text: &str) -> Vec<String> {
    let mut lines = text
        .split('\n')
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn compute_text_delta(before_text: &str, after_text: &str, before_lines: &[String]) -> TextDelta {
    let before = before_text.graphemes(true).collect::<Vec<_>>();
    let after = after_text.graphemes(true).collect::<Vec<_>>();

    let mut prefix = 0;
    while prefix < before.len() && prefix < after.len() && before[prefix] == after[prefix] {
        prefix += 1;
    }

    let mut suffix = 0;
    while suffix < before.len().saturating_sub(prefix)
        && suffix < after.len().saturating_sub(prefix)
        && before[before.len() - 1 - suffix] == after[after.len() - 1 - suffix]
    {
        suffix += 1;
    }

    TextDelta {
        start: expand_index(before_lines, prefix),
        deleted: before[prefix..before.len().saturating_sub(suffix)].concat(),
        inserted: after[prefix..after.len().saturating_sub(suffix)].concat(),
    }
}

fn replace_at_positions(lines: &mut Vec<String>, positions: &[Position], text: &str) {
    for &position in positions.iter().rev() {
        let current_line = &lines[position.y];
        let prefix = current_line
            .graphemes(true)
            .take(position.x)
            .collect::<String>();
        let suffix = current_line
            .graphemes(true)
            .skip(position.x)
            .collect::<String>();
        let parts = text.split('\n').collect::<Vec<_>>();
        if parts.len() == 1 {
            lines[position.y] = format!("{prefix}{}{suffix}", parts[0]);
        } else {
            let mut replacement = Vec::with_capacity(parts.len());
            replacement.push(format!("{prefix}{}", parts[0]));
            for middle in &parts[1..parts.len() - 1] {
                replacement.push((*middle).to_string());
            }
            replacement.push(format!("{}{suffix}", parts[parts.len() - 1]));
            lines.splice(position.y..=position.y, replacement);
        }
    }
}

fn end_position_after_insert(_lines: &[String], start: Position, text: &str) -> Position {
    let parts = text.split('\n').collect::<Vec<_>>();
    if parts.len() == 1 {
        Position {
            y: start.y,
            x: start.x + grapheme_count(parts[0]),
        }
    } else {
        Position {
            y: start.y + parts.len() - 1,
            x: grapheme_count(parts.last().copied().unwrap_or_default()),
        }
    }
}

fn leading_indent(line: &str) -> String {
    line.chars()
        .take_while(|ch| matches!(ch, ' ' | '\t'))
        .collect()
}

fn leading_indent_width(line: &str) -> usize {
    grapheme_count(&leading_indent(line))
}

pub fn grapheme_count(text: &str) -> usize {
    text.graphemes(true).count()
}

pub fn grapheme_byte_index(line: &str, grapheme_index: usize) -> usize {
    if grapheme_index == 0 {
        return 0;
    }

    line.grapheme_indices(true)
        .nth(grapheme_index)
        .map(|(index, _)| index)
        .unwrap_or(line.len())
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}
