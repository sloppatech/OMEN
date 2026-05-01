use crate::agent::tools::ToolCall;
use crate::app::{App, Focus};
use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span, Text},
    Frame,
};
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Debug, PartialEq, Eq)]
enum LineKind {
    Prose,
    CodeFence,
    CodeFenceMarker(String),
    Header,
    ListItem,
}

impl App {
    pub fn draw(&mut self, frame: &mut Frame) {
        let area = frame.size();

        self.pane_renderer
            .clear_background(frame, area, &self.theme_manager.active_theme);

        let chunks = self.pane_renderer.build_main_layout(area);
        self.menu_bar.draw_bar(
            chunks[0],
            frame.buffer_mut(),
            &self.theme_manager.active_theme,
        );

        let main_body = self
            .pane_renderer
            .build_content_layout(chunks[1], self.pane_layout.show_terminal);

        if self.pane_layout.show_config {
            self.draw_config_view(main_body[0], frame);
        } else {
            self.draw_main_content(main_body[0], frame);
        }

        if self.pane_layout.show_terminal {
            self.draw_terminal(main_body[1], frame);
        }

        self.frame_count = self.frame_count.wrapping_add(1);
        self.needs_redraw = false;
        self.draw_status(chunks[2], frame);

        if self.menu_bar.is_open {
            self.menu_bar.render_dropdown(
                area,
                frame.buffer_mut(),
                &self.theme_manager.active_theme,
            );
        }

        self.draw_overlays(area, frame);
    }

    fn draw_main_content(&mut self, area: Rect, frame: &mut Frame) {
        let content_chunks = self.pane_renderer.build_main_content_layout(
            area,
            self.pane_layout.show_tree,
            self.pane_layout.show_artifacts,
        );

        let mut current_chunk = 0;
        if self.pane_layout.show_tree {
            let left_area = content_chunks[current_chunk];
            let left_chunks = self.pane_renderer.build_tree_panel_layout(left_area);
            self.pane_layout.tree.draw(
                left_chunks[0],
                frame.buffer_mut(),
                self.focus == Focus::Tree,
                &self.theme_manager.active_theme,
            );
            self.draw_tool_pane(left_chunks[1], frame);
            current_chunk += 1;
        }

        let center_area = content_chunks[current_chunk];
        current_chunk += 1;

        self.draw_center_content(center_area, frame);

        if self.pane_layout.show_artifacts {
            let art_chunk = content_chunks[current_chunk];
            self.draw_right_content(art_chunk, frame);
        }
    }

    fn draw_center_content(&mut self, area: Rect, frame: &mut Frame) {
        let center_chunks = self
            .pane_renderer
            .build_center_layout(area, &self.input_pane.input_buffer);

        self.pane_renderer
            .update_history_dims(center_chunks[0].width, center_chunks[0].height);
        self.pane_renderer
            .update_input_dims(center_chunks[1].width, center_chunks[1].height);
        self.draw_history(center_chunks[0], frame);
        self.draw_input(center_chunks[1], frame);
    }

    fn draw_right_content(&mut self, area: Rect, frame: &mut Frame) {
        let right_chunks = self
            .pane_renderer
            .build_right_layout(area, self.pane_layout.show_debug);

        self.pane_renderer
            .update_artifact_dims(right_chunks[0].width, right_chunks[0].height);
        self.draw_artifact(right_chunks[0], frame);

        if self.pane_layout.show_debug {
            self.draw_debug(right_chunks[1], frame);
        }
    }

    fn draw_overlays(&self, area: Rect, frame: &mut Frame) {
        if let Some(call) = &self.tool_state.pending_tool_call {
            self.draw_tool_prompt(call, area, frame);
        }

        if let Some(model_id) = &self.model_state.pending_change {
            self.draw_unload_prompt(model_id, area, frame);
        }

        if self.pane_layout.show_help {
            self.draw_help(area, frame);
        }

        if self.pane_layout.show_security {
            self.draw_security_settings(area, frame);
        }

        if self.pane_layout.show_sessions {
            self.draw_sessions(area, frame);
        }

        if self.pane_layout.show_mcp_servers {
            self.draw_mcp_servers(area, frame);
        }

        if self.pane_layout.show_plan {
            self.draw_plan_overlay(area, frame);
        }

        if self.pane_layout.show_health {
            self.draw_health_overlay(area, frame);
        }

        if self.pane_layout.show_config {
            if let Some(picker) = &self.config_editor.picker {
                self.draw_config_picker(picker, area, frame);
            }
        }

        if self.focus == Focus::HostInput {
            self.draw_host_input(area, frame);
        }

        if self.focus == Focus::DocsIngest {
            self.draw_docs_ingest_overlay(area, frame);
        }

        if let Some(ref state) = self.tool_pane_state.invoke.clone() {
            crate::ui::render::draw_tool_invoke_overlay(
                frame,
                area,
                state,
                &self.theme_manager.active_theme,
            );
        }
        if let Some(ref state) = self.tool_pane_state.inspect.clone() {
            crate::ui::render::draw_tool_inspect_overlay(
                frame,
                area,
                state,
                &self.theme_manager.active_theme,
            );
        }
    }

    fn draw_tool_prompt(&self, call: &ToolCall, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_tool_prompt(
            frame,
            area,
            call,
            self.ui_state.tool_confirm_index,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_unload_prompt(&self, model_id: &str, area: Rect, frame: &mut Frame) {
        if let Some(current_model) = &self.model_state.loaded_id {
            crate::ui::render::draw_unload_prompt(
                frame,
                area,
                current_model,
                model_id,
                self.ui_state.unload_confirm_index,
                &self.theme_manager.active_theme,
            );
        } else {
            self.draw_startup_prompt(model_id, area, frame);
        }
    }

    fn draw_startup_prompt(&self, model_id: &str, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_startup_prompt(
            frame,
            area,
            model_id,
            self.ui_state.unload_confirm_index,
            &self.theme_manager.active_theme,
        );
    }

    /// Keep debug_output under ~100 KB. When exceeded, drop everything before
    /// the first newline past the 20 KB mark so we retain the most recent output.
    pub(super) fn cap_debug_output(&mut self) {
        self.debug_state.cap_output();
    }

    /// Append a structured log entry to the debug pane and, for ERROR level, also write
    /// to the persistent error log at `~/.config/omen/error.log`.
    ///
    /// `level` must be one of: "error", "warn", "info", "debug".
    /// Lines are formatted as `[LEVEL][Tag] message`.
    pub(super) fn log_msg(&mut self, level: &str, tag: &str, msg: &str) {
        let prefix = match level {
            "error" => "[ERROR]",
            "warn" => "[WARN]",
            "info" => "[INFO]",
            _ => "[DEBUG]",
        };
        let line = format!("\n{prefix}[{tag}] {msg}\n");
        self.debug_state.append(&line);

        if level == "error" {
            if let Ok(dir) = crate::paths::config_dir() {
                let log_path = dir.join("error.log");
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&log_path)
                {
                    let ts = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S");
                    let _ = writeln!(f, "{ts} {prefix}[{tag}] {msg}");
                }
            }
        }
    }

    /// Write the current debug output to a timestamped file in ~/.config/omen/logs/.
    /// Returns the path on success.
    pub(super) fn export_session_to_markdown(&mut self) -> Result<std::path::PathBuf, String> {
        use std::io::Write;
        let logs_dir = crate::paths::logs_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&logs_dir).map_err(|e| e.to_string())?;
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let sid = if self.session_id.is_empty() {
            "nosession".to_string()
        } else {
            self.session_id.clone()
        };
        let path = logs_dir.join(format!("session_{}_{}.md", sid, ts));

        let mut out = String::new();
        let name = self.ui_state.session_name.clone();
        let model = self.ui_state.model_name.clone();
        out.push_str("# Session Export\n\n");
        out.push_str(&format!(
            "- **Session:** {}\n",
            if name.is_empty() { &sid } else { &name }
        ));
        out.push_str(&format!("- **Model:** {}\n", model));
        out.push_str(&format!(
            "- **Exported:** {}\n\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        ));
        out.push_str("---\n\n");

        for msg in &self.ui_state.chat_history.clone() {
            let role = msg.role.to_uppercase();
            out.push_str(&format!("## {}\n\n", role));
            if !msg.content.is_empty() {
                out.push_str(
                    &crate::app_core::markdown_export::markdown_to_table_friendly_string(
                        &msg.content,
                    ),
                );
                out.push_str("\n\n");
            }
            if let Some(ref calls) = msg.tool_calls {
                for call in calls {
                    out.push_str(&format!("**Tool:** `{}`\n\n", call.function.name));
                    out.push_str(&format!("```json\n{}\n```\n\n", call.function.arguments));
                }
            }
        }

        let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        f.write_all(out.as_bytes()).map_err(|e| e.to_string())?;
        Ok(path)
    }

    pub(super) fn export_debug_log(&mut self) -> Result<std::path::PathBuf, String> {
        use std::io::Write;
        let logs_dir = crate::paths::logs_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&logs_dir).map_err(|e| e.to_string())?;
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let path = logs_dir.join(format!("omen_{}.log", ts));
        let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        f.write_all(self.debug_state.output.as_bytes())
            .map_err(|e| e.to_string())?;
        Ok(path)
    }

    fn draw_debug(&mut self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;
        crate::ui::render::draw_debug(
            frame,
            area,
            &s.debug_output,
            s.debug_scroll,
            s.debug_autoscroll,
            &s.focus,
            &self.config.ui.log_level,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_host_input(&self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_host_input(
            frame,
            area,
            &self.ui_state.host_input_buffer,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_help(&self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_help(
            frame,
            area,
            self.ui_state.help_scroll,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_security_settings(&self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_security_settings(
            frame,
            area,
            &self.config.security,
            self.ui_state.unsafe_selfmod_enabled,
            self.security_cursor,
            &self.theme_manager.active_theme,
            self.ui_state.security_edit_mode,
            &self.ui_state.security_edit_buffer,
        );
    }

    fn draw_sessions(&self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;
        crate::ui::render::draw_sessions(
            frame,
            area,
            &s.available_sessions,
            &s.sessions_marked,
            s.session_cursor,
            s.session_delete_mode,
            s.session_delete_confirm,
            s.session_delete_confirm_sel,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_mcp_servers(&self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;
        crate::ui::render::draw_mcp_servers(
            frame,
            area,
            &s.mcp_servers,
            self.pane_layout.mcp_cursor,
            &self.theme_manager.active_theme,
        );
    }

    /// Classify and word-wrap raw text, preserving markdown block context per wrapped line.
    fn annotate_and_wrap(text: &str, width: usize) -> Vec<(LineKind, String)> {
        let mut result = Vec::new();
        let mut in_code_block = false;
        for raw_line in text.split('\n') {
            let trimmed = raw_line.trim_start();
            if trimmed.starts_with("```") {
                result.push((
                    LineKind::CodeFenceMarker(trimmed.trim_start_matches('`').trim().to_string()),
                    raw_line.to_string(),
                ));
                in_code_block = !in_code_block;
                continue;
            }
            let kind = if in_code_block {
                LineKind::CodeFence
            } else if trimmed.starts_with('#') {
                LineKind::Header
            } else if trimmed.starts_with("- ")
                || trimmed.starts_with("* ")
                || (trimmed.len() > 2 && trimmed.starts_with("• "))
            {
                LineKind::ListItem
            } else {
                LineKind::Prose
            };
            if width == 0 || raw_line.is_empty() {
                result.push((kind, raw_line.to_string()));
                continue;
            }
            let mut current_line = String::new();
            let mut current_width = 0usize;
            for c in raw_line.chars() {
                let cw = UnicodeWidthChar::width(c).unwrap_or(0);
                if current_width + cw > width && !current_line.is_empty() {
                    result.push((kind.clone(), std::mem::take(&mut current_line)));
                    current_width = 0;
                }
                current_line.push(c);
                current_width += cw;
            }
            result.push((kind, current_line));
        }
        result
    }

    /// Compute per-character inline styles for a prose line (bold, italic, inline code).
    /// Returns per-character optional styles. `None` = skip this char (syntax marker).
    fn inline_char_styles(
        chars: &[char],
        base: Style,
        code_style: Style,
        bold_style: Style,
        italic_style: Style,
    ) -> Vec<Option<Style>> {
        let n = chars.len();
        let mut styles: Vec<Option<Style>> = vec![Some(base); n];
        let mut i = 0;
        while i < n {
            if chars[i] == '`' {
                if let Some(rel) = (1..=n.saturating_sub(i + 1))
                    .find(|&d| d > 0 && i + d < n && chars[i + d] == '`')
                {
                    let end = i + rel;
                    styles[i] = None; // opening backtick
                    styles[end] = None; // closing backtick
                    for k in (i + 1)..end {
                        styles[k] = Some(code_style);
                    }
                    i = end + 1;
                    continue;
                }
            } else if chars[i] == '*' {
                if i + 1 < n && chars[i + 1] == '*' {
                    // Look for closing **
                    if let Some(rel) = (2..n.saturating_sub(i))
                        .find(|&d| i + d + 1 < n && chars[i + d] == '*' && chars[i + d + 1] == '*')
                    {
                        let end = i + rel + 1;
                        styles[i] = None;
                        styles[i + 1] = None; // opening **
                        styles[end] = None;
                        styles[end - 1] = None; // closing **
                        for k in (i + 2)..(end - 1) {
                            styles[k] = Some(bold_style);
                        }
                        i = end + 1;
                        continue;
                    }
                } else if i + 1 < n && chars[i + 1] != ' ' {
                    // Look for closing * (not part of **)
                    if let Some(rel) = (1..n.saturating_sub(i)).find(|&d| {
                        chars[i + d] == '*' && (i + d + 1 >= n || chars[i + d + 1] != '*')
                    }) {
                        let end = i + rel;
                        styles[i] = None; // opening *
                        styles[end] = None; // closing *
                        for k in (i + 1)..end {
                            styles[k] = Some(italic_style);
                        }
                        i = end + 1;
                        continue;
                    }
                }
            }
            i += 1;
        }
        styles
    }

    /// Returns (raw_chars_to_skip, synthetic_display_prefix, prefix_style).
    fn block_prefix_info(
        kind: &LineKind,
        line: &str,
        comment_style: Style,
        header_style: Style,
        text_style: Style,
    ) -> (usize, &'static str, Style) {
        match kind {
            LineKind::Header => {
                let level = line.chars().take_while(|&c| c == '#').count();
                let skip = (level + 1).min(line.chars().count()); // '###' + ' '
                let prefix: &'static str = match level {
                    1 => "━━ ",
                    2 => "── ",
                    _ => "╌╌ ",
                };
                (skip, prefix, header_style)
            }
            LineKind::ListItem => {
                let trimmed = line.trim_start();
                if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                    (2, "  • ", text_style)
                } else {
                    (0, "    ", text_style)
                }
            }
            LineKind::CodeFenceMarker(_) => {
                // Skip entire line (the ``` markers); display a horizontal rule.
                (line.chars().count(), "╌╌╌╌╌╌╌╌", comment_style)
            }
            LineKind::CodeFence => (0, "│ ", comment_style),
            LineKind::Prose => (0, "", text_style),
        }
    }

    fn wrap_text(text: &str, width: usize) -> Vec<String> {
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

    fn get_visual_pos(text: &str, cursor: usize, width: usize) -> (usize, usize) {
        if width == 0 {
            return (0, 0);
        }
        let mut v_line = 0;
        let mut v_col = 0;
        let mut char_count = 0;
        for part in text.split('\n') {
            let mut current_width = 0;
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
            char_count += 1;
            v_line += 1;
            v_col = 0;
        }
        (v_line, v_col)
    }

    fn get_raw_pos_from_visual(text: &str, v_line: usize, v_col: usize, width: usize) -> usize {
        if width == 0 {
            return 0;
        }
        let mut cur_v_line = 0;
        let mut char_count = 0;
        for part in text.split('\n') {
            let mut current_width = 0;
            let mut visual_line_start_char_count = char_count;
            for c in part.chars() {
                let char_width = UnicodeWidthChar::width(c).unwrap_or(0);
                if current_width + char_width > width && current_width > 0 {
                    if cur_v_line == v_line {
                        return visual_line_start_char_count + v_col;
                    }
                    cur_v_line += 1;
                    current_width = 0;
                    visual_line_start_char_count = char_count;
                }
                char_count += 1;
                current_width += char_width;
            }
            if cur_v_line == v_line {
                return visual_line_start_char_count + v_col;
            }
            char_count += 1;
            cur_v_line += 1;
        }
        text.chars().count()
    }

    fn render_markdown_with_selection(
        &self,
        content: &str,
        _wrapped_lines: &[String],
        cursor: usize,
        selection: Option<(usize, usize)>,
        is_focused: bool,
        width: usize,
        msg_ranges: &[(bool, usize, usize)],
    ) -> Text<'static> {
        let annotated = Self::annotate_and_wrap(content, width);
        let chars: Vec<char> = content.chars().collect();
        let char_count = chars.len();
        let mut raw_pos = 0usize;
        let mut lines: Vec<Line<'static>> = Vec::new();

        let assistant_prose = self.theme_manager.active_theme.text();
        let user_prose = self.theme_manager.active_theme.text();
        let code_style = self.theme_manager.active_theme.keyword();
        let code_inline = self.theme_manager.active_theme.string();
        let header_style = self.theme_manager.active_theme.header();
        let user_label_style = user_prose.add_modifier(ratatui::style::Modifier::BOLD);
        let asst_label_style = assistant_prose.add_modifier(ratatui::style::Modifier::DIM);
        let cursor_style = self
            .theme_manager
            .active_theme
            .dropdown_item_selected()
            .bg(self.theme_manager.active_theme.get_fg())
            .fg(self.theme_manager.active_theme.get_bg());
        let sel_style = self.theme_manager.active_theme.dropdown_item_selected();
        let user_bg = self.theme_manager.active_theme.user_msg_bg();
        let asst_bg = self.theme_manager.active_theme.assistant_msg_bg();

        // Look up which role (user/assistant) owns a given raw char position.
        let role_at = |rp: usize| -> bool /* is_user */ {
            msg_ranges
                .iter()
                .find(|(_, s, e)| rp >= *s && rp < *e)
                .map(|(u, _, _)| *u)
                .unwrap_or(false)
        };

        // Highlight override: selection / cursor take priority over any other style.
        let highlight = |rp: usize| -> Option<Style> {
            if let Some((s, e)) = selection {
                let (lo, hi) = if s < e { (s, e) } else { (e, s) };
                if rp >= lo && rp < hi {
                    return Some(sel_style);
                }
            }
            if rp == cursor && is_focused {
                return Some(cursor_style);
            }
            None
        };

        for (_v_idx, (kind, line_str)) in annotated.iter().enumerate() {
            let is_user = role_at(raw_pos);
            let prose_style = if is_user { user_prose } else { assistant_prose };

            // Detect role label lines ("USER:" / "ASSISTANT:") and style them as headers.
            let is_role_label = matches!(kind, LineKind::Prose)
                && (line_str == "USER:" || line_str == "ASSISTANT:");

            let base_style = if is_role_label {
                if is_user {
                    user_label_style
                } else {
                    asst_label_style
                }
            } else {
                match kind {
                    LineKind::CodeFence | LineKind::CodeFenceMarker(_) => code_style,
                    LineKind::Header => header_style,
                    LineKind::ListItem | LineKind::Prose => prose_style,
                }
            };

            let (skip_n, disp_prefix, prefix_style) =
                Self::block_prefix_info(kind, line_str, code_style, header_style, prose_style);

            // For role label lines, use no prefix and no skip — render as-is.
            let (skip_n, disp_prefix, prefix_style) = if is_role_label {
                (0usize, "", base_style)
            } else {
                (skip_n, disp_prefix, prefix_style)
            };

            let mut spans: Vec<Span<'static>> = Vec::new();

            // Synthetic display prefix (not backed by raw chars).
            if !disp_prefix.is_empty() {
                spans.push(Span::styled(disp_prefix, prefix_style));
            }

            // Advance past block-level syntax chars (no spans emitted).
            let skip_n_actual = skip_n.min(line_str.chars().count());
            for _ in 0..skip_n_actual {
                raw_pos += 1;
            }

            // Inline rendering for the remainder of the line.
            let remainder: Vec<char> = line_str.chars().skip(skip_n_actual).collect();
            let prose_bold = prose_style.add_modifier(ratatui::style::Modifier::BOLD);
            let prose_italic = prose_style.add_modifier(ratatui::style::Modifier::ITALIC);
            let per_char: Vec<Option<Style>> = match kind {
                LineKind::Prose | LineKind::ListItem => Self::inline_char_styles(
                    &remainder,
                    base_style,
                    code_inline,
                    prose_bold,
                    prose_italic,
                ),
                _ => remainder.iter().map(|_| Some(base_style)).collect(),
            };

            let mut run = String::new();
            let mut run_style = base_style;

            for (ci, &c) in remainder.iter().enumerate() {
                let opt_style = per_char[ci];
                let final_style =
                    highlight(raw_pos).unwrap_or_else(|| opt_style.unwrap_or(base_style));
                let visible = highlight(raw_pos).is_some() || opt_style.is_some();

                if visible {
                    if final_style == run_style {
                        run.push(c);
                    } else {
                        if !run.is_empty() {
                            spans.push(Span::styled(run, run_style));
                        }
                        run = c.to_string();
                        run_style = final_style;
                    }
                } else if !run.is_empty() {
                    // Flush before skipping, so styles don't bleed across hidden chars.
                    spans.push(Span::styled(run, run_style));
                    run = String::new();
                    run_style = base_style;
                }
                raw_pos += 1;
            }
            if !run.is_empty() {
                spans.push(Span::styled(run, run_style));
            }

            // End-of-line cursor block (cursor sits on the '\n' or after last char).
            if raw_pos == cursor && is_focused {
                spans.push(Span::styled(" ", cursor_style));
            }

            // Apply per-message background to the whole line.
            let line_bg = if is_user { user_bg } else { asst_bg };
            let mut line = Line::from(spans);
            if let Some(bg) = line_bg {
                line.style = Style::default().bg(bg);
            }
            lines.push(line);

            // Advance past the '\n' separator between logical lines.
            if raw_pos < char_count && chars[raw_pos] == '\n' {
                raw_pos += 1;
            }
        }
        Text::from(lines)
    }

    fn draw_artifact(&mut self, area: Rect, frame: &mut Frame) {
        let mut state = crate::ui::render::ArtifactDrawState {
            artifact: self.artifact_state.active.as_mut(),
            focused: self.focus == Focus::Artifact,
            doc_progress: self.ui_state.doc_progress.as_ref(),
            doc_summary: self.ui_state.doc_summary.as_ref(),
        };
        crate::ui::render::draw_artifact(frame, area, &mut state, &self.theme_manager.active_theme);
    }

    pub(super) fn invalidate_history_cache(&mut self) {
        self.input_pane.invalidate_history_cache();
        self.needs_redraw = true;
    }

    fn draw_history(&mut self, area: Rect, frame: &mut Frame) {
        self.input_pane
            .ensure_history_cache(&self.ui_state.chat_history);
        crate::ui::render::draw_history(
            frame,
            area,
            self.input_pane.history_render_messages(),
            self.ui_state.chat_auto_scroll,
            self.ui_state.chat_scroll,
            self.ui_state.chat_cursor,
            self.ui_state.chat_selection,
            self.input_pane.history_char_count,
            &self.ui_state.focus,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_input(&self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_input(
            frame,
            area,
            &self.ui_state.input_buffer,
            self.input_pane.input_cursor,
            &self.ui_state.focus,
            self.is_generating(),
            &self.theme_manager.active_theme,
        );
    }

    fn draw_terminal(&self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_terminal(
            frame,
            area,
            &self.ui_state.focus,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_tool_pane(&mut self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;
        let focused = self.focus == Focus::ToolPane;
        crate::ui::render::draw_tool_pane(
            frame,
            area,
            s.executing_tool_name.as_deref(),
            s.executing_tool_elapsed_ms,
            &s.tool_call_log,
            &self.tool_pane_state,
            focused,
            &self.theme_manager.active_theme,
        );
        if focused {
            self.needs_redraw = true;
        }
    }

    fn draw_plan_overlay(&self, area: Rect, frame: &mut Frame) {
        let plan_guard = self.active_plan.lock();
        let content = if let Some(plan) = plan_guard.as_ref() {
            plan.format_checklist()
        } else {
            "No active plan.".to_string()
        };
        drop(plan_guard);

        crate::ui::render::draw_plan_overlay(
            frame,
            area,
            &content,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_health_overlay(&self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_health_overlay(
            frame,
            area,
            &self.ui_state,
            &self.theme_manager.active_theme,
        );
    }

    fn draw_status(&mut self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;

        let plan_guard = self.active_plan.lock();
        let (plan_total, plan_done, plan_in_progress) = if let Some(plan) = plan_guard.as_ref() {
            let total = plan.steps.len();
            let done = plan
                .steps
                .iter()
                .filter(|s| {
                    use crate::agent::plan::PlanStepStatus;
                    s.status == PlanStepStatus::Completed || s.status == PlanStepStatus::Skipped
                })
                .count();
            let in_prog = plan
                .steps
                .iter()
                .filter(|s| {
                    use crate::agent::plan::PlanStepStatus;
                    s.status == PlanStepStatus::InProgress
                })
                .count();
            (total, done, in_prog)
        } else {
            (0, 0, 0)
        };
        drop(plan_guard);

        let status_state = crate::ui::render::StatusBarState {
            connected: s.connected,
            model_loaded: s.model_loaded,
            loaded_model_id: s.loaded_model_id.as_deref(),
            model_name: &s.model_name,
            host: &s.host,
            port: s.port,
            show_host: s.show_host,
            reasoning_mode: s.reasoning_mode,
            focus: &s.focus,
            context_tokens_used: s.context_tokens_used,
            context_max: s.context_max,
            context_safety_margin: s.context_safety_margin,
            qdrant_healthy: s.qdrant_healthy,
            plan_total,
            plan_done,
            plan_in_progress,
            generating: self.is_generating(),
            generating_since: self.model_state.generating_since,
            tool_name: self.tool_state.executing_tool_name.as_deref(),
            tool_elapsed_ms: self.ui_state.executing_tool_elapsed_ms,
            last_toks_per_sec: self.model_state.last_toks_per_sec,
            llm_phase: self.ui_state.llm_phase.as_deref(),
            verifier_status: &self.ui_state.verifier_status,
            verifier_checking: self.ui_state.verifier_checking,
        };

        crate::ui::render::draw_status(
            frame,
            area,
            &status_state,
            &self.theme_manager.active_theme,
        );

        if self.is_generating() {
            self.needs_redraw = true;
        } else {
            self.model_state.generating_since = None;
        }
    }
}
