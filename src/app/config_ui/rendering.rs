use crate::app::App;
use crate::app_core::state::config_editor::{ConfigItemKind, ConfigPicker};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    widgets::{Block, Borders},
    Frame,
};

impl App {
    pub(crate) fn draw_config_view(&mut self, area: Rect, frame: &mut Frame) {
        let items = self.config_items();

        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Min(0),
                Constraint::Length(7),
            ])
            .split(area);

        let list_area = layout[0];
        let detail_area = layout[1];
        let buttons_area = layout[2];

        let visible_height = list_area.height.saturating_sub(2) as usize;
        self.config_editor.list_page = visible_height.max(1);
        if (self.config_editor.cursor as u16) < self.config_editor.scroll {
            self.config_editor.scroll = self.config_editor.cursor as u16;
        } else if (self.config_editor.cursor as u16)
            >= self.config_editor.scroll + list_area.height.saturating_sub(2)
        {
            self.config_editor.scroll = (self.config_editor.cursor as u16)
                .saturating_sub(list_area.height.saturating_sub(3));
        }
        let max_scroll = (items.len().saturating_sub(1) as u16)
            .saturating_sub(list_area.height.saturating_sub(3));
        if self.config_editor.scroll > max_scroll {
            self.config_editor.scroll = max_scroll;
        }

        crate::ui::render::draw_config_list(
            frame,
            list_area,
            &crate::ui::render::ConfigListDrawState {
                config_items: &items,
                cursor: self.config_editor.cursor,
                scroll: self.config_editor.scroll,
                focus: &format!("{:?}", self.config_editor.focus),
            },
            &self.theme_manager.active_theme,
        );

        self.draw_config_detail(detail_area, frame);
        self.draw_config_buttons(buttons_area, frame);
    }

    pub(crate) fn draw_config_detail(&mut self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;
        let items = self.config_items();
        let selected = items.get(s.config_cursor);

        let title = selected
            .map(|it| format!(" {} ", it.key))
            .unwrap_or_else(|| " Details ".into());

        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .title_style(self.theme_manager.active_theme.menu_label_active())
            .border_style(if s.config_focus == "Editor" {
                self.theme_manager.active_theme.border_active()
            } else {
                self.theme_manager.active_theme.border_inactive()
            });
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(5), Constraint::Min(0)])
            .split(inner);

        let (desc, hint) = match selected.map(|it| it.kind) {
            Some(ConfigItemKind::Field(f)) => crate::ui::render::config_field_help(f),
            Some(ConfigItemKind::Header) | None => ("", ""),
        };
        let current_value = selected.map(|it| it.value.clone()).unwrap_or_default();
        let header = format!("Current: {}\n\n{}\n\nHint: {}", current_value, desc, hint);
        frame.render_widget(
            ratatui::widgets::Paragraph::new(header)
                .style(self.theme_manager.active_theme.text())
                .wrap(ratatui::widgets::Wrap { trim: true }),
            chunks[0],
        );

        if s.config_editing {
            let editor_state = crate::ui::render::ConfigEditorDrawState {
                edit_field: self.config_editor.edit_field.as_ref(),
                edit_buffer: &s.config_edit_buffer,
                edit_cursor: s.config_edit_cursor,
                edit_scroll: s.config_edit_scroll,
            };
            crate::ui::render::draw_config_editor(
                frame,
                chunks[1],
                &editor_state,
                &self.theme_manager.active_theme,
            );
        }
    }

    pub(crate) fn draw_config_buttons(&self, area: Rect, frame: &mut Frame) {
        let s = &self.ui_state;
        crate::ui::render::draw_config_buttons(
            frame,
            area,
            &s.config_focus,
            s.config_button_cursor,
            s.config_restart_required,
            &self.theme_manager.active_theme,
        );
    }

    pub(crate) fn draw_config_editor(&mut self, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_config_editor(
            frame,
            area,
            &crate::ui::render::ConfigEditorDrawState {
                edit_field: self.config_editor.edit_field.as_ref(),
                edit_buffer: &self.ui_state.config_edit_buffer,
                edit_cursor: self.ui_state.config_edit_cursor,
                edit_scroll: self.ui_state.config_edit_scroll,
            },
            &self.theme_manager.active_theme,
        );
    }

    pub(crate) fn draw_config_picker(&self, picker: &ConfigPicker, area: Rect, frame: &mut Frame) {
        crate::ui::render::draw_config_picker(
            frame,
            area,
            &picker.title,
            &picker.options,
            picker.cursor,
            picker.scroll,
            &self.theme_manager.active_theme,
        );
    }
}
