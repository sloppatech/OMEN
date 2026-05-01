use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

pub fn draw_help(frame: &mut Frame, area: Rect, help_scroll: u16, theme: &crate::ui::theme::Theme) {
    let help_text = r#"
 OMEN Keyboard Shortcuts:
 ────────────────────────
 Global:
  • CTRL+Q: Quit
  • F1: Toggle this Help
  • ESC: Open/Close Menu
  • CTRL+Left/Right: Switch Panes
  • CTRL+Up/Down: Switch Within Pane
  • CTRL+K C: Clear Chat
  • CTRL+K S: Open Config
  • CTRL+K H: Health / Metrics
  • CTRL+K A: Toggle Artifacts
  • CTRL+K D: Toggle Debug
  • CTRL+K B: Debug Autoscroll
  • CTRL+O: Toggle File Tree
  • CTRL+T: Toggle Terminal
   • CTRL+S: Security Settings
   • CTRL+R: Refresh Models
   • CTRL+K L: Load Session
   • CTRL+L: Load Session (legacy)

 Tree Pane:
  • Up/Down: Navigate
  • Enter: Expand Dir / Load File to Artifacts

 Input Pane:
  • Enter: Send Message

 Tool Confirmation:
  • Left/Right: Select Option
  • Enter: Confirm

 ────────────────────────────────────────
 OMEN — SloppaTech SlopWare © 2026
"#;
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Help / Shortcuts ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let popup_area = Rect::new(
        area.x + area.width / 4,
        area.y + area.height / 8,
        area.width / 2,
        area.height * 3 / 4,
    );

    frame.render_widget(Clear, popup_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in popup_area.top()..popup_area.bottom() {
        for x in popup_area.left()..popup_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(
        Paragraph::new(help_text)
            .block(block)
            .style(theme.dropdown_bg())
            .wrap(Wrap { trim: false })
            .scroll((help_scroll, 0)),
        popup_area,
    );
}
