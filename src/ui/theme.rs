use anyhow::Result;
use ratatui::style::{Color, Modifier, Style};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThemeKind {
    CorporateAmber,
    IbmBlue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub bg: String,
    pub fg: String,
    pub border_active: String,
    pub border_inactive: String,
    pub status_bg: String,
    pub status_fg: String,
    pub status_online: String,
    pub status_offline: String,
    pub menu_bg: String,
    pub menu_fg: String,
    pub menu_highlight_bg: String,
    pub menu_highlight_fg: String,
    pub popup_bg: String,
    pub popup_fg: String,
    /// Foreground for unselected dropdown/menu/list items. Empty string falls back to popup_fg.
    #[serde(default)]
    pub dropdown_item_fg: String,
    pub syntax_keyword: String,
    pub syntax_string: String,
    pub syntax_comment: String,
    pub syntax_header: String,
    /// Background for user message blocks. Empty string = terminal default.
    #[serde(default)]
    pub user_msg_bg: String,
    /// Background for assistant message blocks. Empty string = terminal default.
    #[serde(default)]
    pub assistant_msg_bg: String,
}

fn parse_color(s: &str) -> Color {
    if s.starts_with('#') {
        if s.len() == 7 {
            let r = u8::from_str_radix(&s[1..3], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[3..5], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[5..7], 16).unwrap_or(0);
            return Color::Rgb(r, g, b);
        }
    } else if s.starts_with("rgb(") {
        let parts: Vec<&str> = s[4..s.len() - 1].split(',').collect();
        if parts.len() == 3 {
            let r = parts[0].trim().parse().unwrap_or(0);
            let g = parts[1].trim().parse().unwrap_or(0);
            let b = parts[2].trim().parse().unwrap_or(0);
            return Color::Rgb(r, g, b);
        }
    }

    match s.to_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "gray" => Color::Gray,
        "darkgray" => Color::DarkGray,
        _ => {
            if let Ok(idx) = s.parse::<u8>() {
                Color::Indexed(idx)
            } else {
                Color::Reset
            }
        }
    }
}

impl Theme {
    pub fn load_from_dir(dir: &Path, name: &str) -> Result<Self> {
        let path = dir.join(format!("{}.toml", name));
        if !path.exists() {
            if name == "CorporateAmber" {
                return Ok(Self::corporate_amber());
            }
            if name == "IbmBlue" {
                return Ok(Self::ibm_blue());
            }
            return Ok(Self::corporate_amber());
        }
        let content = fs::read_to_string(path)?;
        let theme: Theme = toml::from_str(&content)?;
        Ok(theme)
    }

    #[allow(dead_code)]
    pub fn load(name: &str) -> Result<Self> {
        Self::load_from_dir(Path::new("themes"), name)
    }

    pub fn corporate_amber() -> Self {
        Self {
            name: "Corporate Amber".into(),
            bg: "black".into(),
            fg: "214".into(),
            border_active: "214".into(),
            border_inactive: "240".into(),
            status_bg: "208".into(),
            status_fg: "black".into(),
            status_online: "green".into(),
            status_offline: "red".into(),
            menu_bg: "208".into(),
            menu_fg: "black".into(),
            menu_highlight_bg: "214".into(),
            menu_highlight_fg: "black".into(),
            popup_bg: "208".into(),
            popup_fg: "black".into(),
            dropdown_item_fg: "black".into(),
            syntax_keyword: "214".into(),
            syntax_string: "223".into(),
            syntax_comment: "242".into(),
            syntax_header: "33".into(),
            user_msg_bg: "237".into(), // dark gray — user blocks stand out from black bg
            assistant_msg_bg: "235".into(), // slightly darker charcoal for OMEN blocks
        }
    }

    pub fn ibm_blue() -> Self {
        Self {
            name: "IBM Blue".into(),
            bg: "rgb(0, 0, 170)".into(),
            fg: "rgb(170, 170, 170)".into(),
            border_active: "white".into(),
            border_inactive: "rgb(0, 0, 128)".into(),
            status_bg: "rgb(170, 170, 170)".into(),
            status_fg: "black".into(),
            status_online: "rgb(85, 255, 85)".into(),
            status_offline: "rgb(255, 85, 85)".into(),
            menu_bg: "rgb(170, 170, 170)".into(),
            menu_fg: "black".into(),
            menu_highlight_bg: "white".into(),
            menu_highlight_fg: "black".into(),
            popup_bg: "rgb(170, 170, 170)".into(),
            popup_fg: "black".into(),
            dropdown_item_fg: "black".into(),
            syntax_keyword: "white".into(),
            syntax_string: "rgb(255, 255, 85)".into(),
            syntax_comment: "rgb(85, 255, 85)".into(),
            syntax_header: "rgb(85, 255, 255)".into(),
            user_msg_bg: "rgb(30, 30, 200)".into(), // slightly lighter/violet blue
            assistant_msg_bg: "rgb(12, 12, 184)".into(), // subtler blue for OMEN blocks
        }
    }

    pub fn get_bg(&self) -> Color {
        parse_color(&self.bg)
    }
    pub fn get_fg(&self) -> Color {
        parse_color(&self.fg)
    }
    pub fn get_online_color(&self) -> Color {
        parse_color(&self.status_online)
    }
    pub fn get_offline_color(&self) -> Color {
        parse_color(&self.status_offline)
    }

    pub fn text(&self) -> Style {
        Style::default().fg(parse_color(&self.fg))
    }
    pub fn border_active(&self) -> Style {
        Style::default().fg(parse_color(&self.border_active))
    }
    pub fn border_inactive(&self) -> Style {
        Style::default().fg(parse_color(&self.border_inactive))
    }
    pub fn statusbar(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.status_fg))
            .bg(parse_color(&self.status_bg))
    }
    pub fn menubar_bg(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.menu_fg))
            .bg(parse_color(&self.menu_bg))
    }
    pub fn menu_label(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.menu_fg))
            .bg(parse_color(&self.menu_bg))
    }
    pub fn menu_label_active(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.menu_highlight_fg))
            .bg(parse_color(&self.menu_highlight_bg))
            .add_modifier(Modifier::BOLD)
    }
    pub fn dropdown_bg(&self) -> Style {
        Style::default()
            .bg(parse_color(&self.popup_bg))
            .fg(parse_color(&self.popup_fg))
    }
    pub fn dropdown_item(&self) -> Style {
        let fg = if self.dropdown_item_fg.is_empty() {
            &self.popup_fg
        } else {
            &self.dropdown_item_fg
        };
        Style::default()
            .bg(parse_color(&self.popup_bg))
            .fg(parse_color(fg))
    }
    pub fn dropdown_item_selected(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.menu_highlight_fg))
            .bg(parse_color(&self.menu_highlight_bg))
            .add_modifier(Modifier::BOLD)
    }

    pub fn keyword(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.syntax_keyword))
            .add_modifier(Modifier::BOLD)
    }
    pub fn string(&self) -> Style {
        Style::default().fg(parse_color(&self.syntax_string))
    }
    #[allow(dead_code)]
    pub fn comment(&self) -> Style {
        Style::default().fg(parse_color(&self.syntax_comment))
    }
    pub fn header(&self) -> Style {
        Style::default()
            .fg(parse_color(&self.syntax_header))
            .add_modifier(Modifier::BOLD)
    }
    pub fn user_msg_bg(&self) -> Option<Color> {
        if self.user_msg_bg.is_empty() {
            None
        } else {
            Some(parse_color(&self.user_msg_bg))
        }
    }
    pub fn assistant_msg_bg(&self) -> Option<Color> {
        if self.assistant_msg_bg.is_empty() {
            None
        } else {
            Some(parse_color(&self.assistant_msg_bg))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropdown_item_defaults_to_popup_fg_when_omitted() {
        let theme: Theme = toml::from_str(
            r#"
name = "Test"
bg = "black"
fg = "white"
border_active = "cyan"
border_inactive = "gray"
status_bg = "black"
status_fg = "white"
status_online = "green"
status_offline = "red"
menu_bg = "black"
menu_fg = "white"
menu_highlight_bg = "cyan"
menu_highlight_fg = "black"
popup_bg = "235"
popup_fg = "223"
syntax_keyword = "yellow"
syntax_string = "green"
syntax_comment = "gray"
syntax_header = "cyan"
user_msg_bg = "237"
assistant_msg_bg = "235"
"#,
        )
        .expect("theme parses");

        assert_eq!(theme.dropdown_item().fg, Some(Color::Indexed(223)));
    }

    #[test]
    fn dropdown_item_uses_dedicated_fg_when_present() {
        let mut theme = Theme::corporate_amber();
        theme.popup_fg = "223".into();
        theme.dropdown_item_fg = "33".into();

        assert_eq!(theme.dropdown_item().fg, Some(Color::Indexed(33)));
    }
}
