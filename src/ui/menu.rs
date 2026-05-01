use crate::ui::theme;
use ratatui::{
    buffer::Buffer as TuiBuf,
    layout::Rect,
    widgets::{Block, Borders, Widget},
};

fn fill_rect(buf: &mut TuiBuf, rect: Rect, style: ratatui::style::Style) {
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    let line = " ".repeat(rect.width as usize);
    for y in rect.y..rect.y + rect.height {
        buf.set_string(rect.x, y, &line, style);
    }
}

#[derive(Clone, Debug)]
pub enum MenuAction {
    ClearChat,
    OpenSessions,
    OpenConfig,
    Quit,
    ToggleTerminal,
    ToggleArtifacts,
    ToggleTree,
    ToggleDebug,
    ToggleHealth,
    ToggleHost,
    ToggleReasoning,
    RefreshModels,
    SelectModel(String),
    EjectModel,
    ConfigureHost,
    ToggleSecurityConfirmation,
    ToggleSecurityCwd,
    ToggleUnsafeSelfModEdits,
    OpenSecuritySettings,
    Help,
    SelectTheme(String),
    IndexCodebase,
    OpenMcpServers,
    ConnectMcpServer(String),
    DisconnectMcpServer(String),
    DocsIngestHtml,
    ExportSession,
}

pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub action: Option<MenuAction>,
}

pub struct Menu {
    pub label: String,
    pub items: Vec<MenuItem>,
}

pub struct MenuBar {
    pub menus: Vec<Menu>,
    pub active_menu: Option<usize>,
    pub active_item: usize,
    pub is_open: bool,
}

impl MenuBar {
    pub fn default_menus() -> Self {
        Self {
            is_open: false,
            active_menu: None,
            active_item: 0,
            menus: vec![
                Menu {
                    label: "Agent".into(),
                    items: vec![
                        MenuItem {
                            label: "Clear Chat".into(),
                            shortcut: Some("CTRL+K C".into()),
                            action: Some(MenuAction::ClearChat),
                        },
                        MenuItem {
                            label: "Load Session…".into(),
                            shortcut: Some("CTRL+K L".into()),
                            action: Some(MenuAction::OpenSessions),
                        },
                        MenuItem {
                            label: "Export Session…".into(),
                            shortcut: Some("CTRL+K X".into()),
                            action: Some(MenuAction::ExportSession),
                        },
                        MenuItem {
                            label: "Index Codebase".into(),
                            shortcut: Some("CTRL+K I".into()),
                            action: Some(MenuAction::IndexCodebase),
                        },
                        MenuItem {
                            label: "MCP Servers".into(),
                            shortcut: Some("CTRL+K M".into()),
                            action: Some(MenuAction::OpenMcpServers),
                        },
                        MenuItem {
                            label: "──────────────".into(),
                            shortcut: None,
                            action: None,
                        },
                        MenuItem {
                            label: "Quit".into(),
                            shortcut: Some("CTRL+Q".into()),
                            action: Some(MenuAction::Quit),
                        },
                    ],
                },
                Menu {
                    label: "Model".into(),
                    items: vec![
                        MenuItem {
                            label: "Refresh Models".into(),
                            shortcut: Some("CTRL+R".into()),
                            action: Some(MenuAction::RefreshModels),
                        },
                        MenuItem {
                            label: "Eject Current Model".into(),
                            shortcut: None,
                            action: Some(MenuAction::EjectModel),
                        },
                        MenuItem {
                            label: "Reasoning Mode".into(),
                            shortcut: None,
                            action: Some(MenuAction::ToggleReasoning),
                        },
                        MenuItem {
                            label: "Configure Host".into(),
                            shortcut: None,
                            action: Some(MenuAction::ConfigureHost),
                        },
                        MenuItem {
                            label: "──────────────".into(),
                            shortcut: None,
                            action: None,
                        },
                    ],
                },
                Menu {
                    label: "Security".into(),
                    items: vec![
                        MenuItem {
                            label: "Security Settings".into(),
                            shortcut: Some("CTRL+S".into()),
                            action: Some(MenuAction::OpenSecuritySettings),
                        },
                        MenuItem {
                            label: "Require Confirm [ ]".into(),
                            shortcut: None,
                            action: Some(MenuAction::ToggleSecurityConfirmation),
                        },
                        MenuItem {
                            label: "Restrict to CWD [ ]".into(),
                            shortcut: None,
                            action: Some(MenuAction::ToggleSecurityCwd),
                        },
                        MenuItem {
                            label: "Unsafe SelfMod (Session)".into(),
                            shortcut: None,
                            action: Some(MenuAction::ToggleUnsafeSelfModEdits),
                        },
                    ],
                },
                Menu {
                    label: "Settings".into(),
                    items: vec![MenuItem {
                        label: "Open Config".into(),
                        shortcut: Some("CTRL+K S".into()),
                        action: Some(MenuAction::OpenConfig),
                    }],
                },
                Menu {
                    label: "View".into(),
                    items: vec![
                        MenuItem {
                            label: "File Tree".into(),
                            shortcut: Some("CTRL+O".into()),
                            action: Some(MenuAction::ToggleTree),
                        },
                        MenuItem {
                            label: "Terminal".into(),
                            shortcut: Some("CTRL+T".into()),
                            action: Some(MenuAction::ToggleTerminal),
                        },
                        MenuItem {
                            label: "Artifacts Pane".into(),
                            shortcut: Some("CTRL+K A".into()),
                            action: Some(MenuAction::ToggleArtifacts),
                        },
                        MenuItem {
                            label: "Debug Pane".into(),
                            shortcut: Some("CTRL+K D".into()),
                            action: Some(MenuAction::ToggleDebug),
                        },
                        MenuItem {
                            label: "Health / Metrics".into(),
                            shortcut: Some("CTRL+K H".into()),
                            action: Some(MenuAction::ToggleHealth),
                        },
                        MenuItem {
                            label: "Show Host Info".into(),
                            shortcut: None,
                            action: Some(MenuAction::ToggleHost),
                        },
                        MenuItem {
                            label: "──────────────".into(),
                            shortcut: None,
                            action: None,
                        },
                    ],
                },
                Menu {
                    label: "Docs".into(),
                    items: vec![MenuItem {
                        label: "Ingest/Embed HTML Docs…".into(),
                        shortcut: None,
                        action: Some(MenuAction::DocsIngestHtml),
                    }],
                },
                Menu {
                    label: "Help".into(),
                    items: vec![MenuItem {
                        label: "About".into(),
                        shortcut: Some("F1".into()),
                        action: Some(MenuAction::Help),
                    }],
                },
            ],
        }
    }

    pub fn set_models(&mut self, models: &[String], current_model: &str, current_reasoning: bool) {
        if let Some(menu) = self.menus.iter_mut().find(|m| m.label == "Model") {
            menu.items.truncate(4); // Keep Refresh, Eject, Reasoning, Host
            menu.items.push(MenuItem {
                label: "──────────────".into(),
                shortcut: None,
                action: None,
            });

            // Update Reasoning label
            if let Some(item) = menu
                .items
                .iter_mut()
                .find(|i| i.label.contains("Reasoning"))
            {
                item.label = format!(
                    "Reasoning Mode [{}]",
                    if current_reasoning { "X" } else { " " }
                );
            }

            for model in models {
                let label = if model == current_model {
                    format!("• {}", model)
                } else {
                    format!("  {}", model)
                };
                menu.items.push(MenuItem {
                    label,
                    shortcut: None,
                    action: Some(MenuAction::SelectModel(model.clone())),
                });
            }
        }
    }

    pub fn set_themes(&mut self, themes: &[String], current_theme: &str) {
        if let Some(menu) = self.menus.iter_mut().find(|m| m.label == "View") {
            // Keep up to the first separator (base view items). Themes are appended after.
            if let Some(sep) = menu
                .items
                .iter()
                .position(|i| i.label.starts_with("────────"))
            {
                menu.items.truncate(sep + 1);
            }

            for theme_name in themes {
                let label = if theme_name == current_theme {
                    format!("• Theme: {}", theme_name)
                } else {
                    format!("  Theme: {}", theme_name)
                };
                menu.items.push(MenuItem {
                    label,
                    shortcut: None,
                    action: Some(MenuAction::SelectTheme(theme_name.clone())),
                });
            }
        }
    }

    pub fn draw_bar(&self, area: Rect, buf: &mut TuiBuf, theme: &theme::Theme) {
        fill_rect(buf, area, theme.menubar_bg());

        let mut x = area.left() + 1;
        for (i, menu) in self.menus.iter().enumerate() {
            let style = if self.active_menu == Some(i) {
                theme.menu_label_active()
            } else {
                theme.menu_label()
            };

            let label = format!(" {} ", menu.label);
            buf.set_string(x, area.top(), &label, style);
            x += label.len() as u16;
        }
    }

    pub fn render_dropdown(&self, area: Rect, buf: &mut TuiBuf, theme: &theme::Theme) {
        let Some(menu_idx) = self.active_menu else {
            return;
        };
        if !self.is_open {
            return;
        }

        let menu = &self.menus[menu_idx];
        if menu.items.is_empty() {
            return;
        }

        let mut x_offset = 1;
        for i in 0..menu_idx {
            x_offset += self.menus[i].label.len() as u16 + 2;
        }

        let content_width = menu
            .items
            .iter()
            .map(|item| {
                let mut w = item.label.len();
                if let Some(s) = &item.shortcut {
                    w += s.len() + 4;
                }
                w
            })
            .max()
            .unwrap_or(12) as u16;

        let width = content_width + 4;
        let height = menu.items.len() as u16 + 2;
        let drop_x = (area.x + x_offset).min(area.right().saturating_sub(width));
        let drop_y = area.y + 1;

        let dropdown_rect = Rect::new(drop_x, drop_y, width, height);

        fill_rect(buf, dropdown_rect, theme.dropdown_bg());

        Block::default()
            .borders(Borders::ALL)
            .border_style(theme.border_active())
            .render(dropdown_rect, buf);

        for (i, item) in menu.items.iter().enumerate() {
            let y = dropdown_rect.top() + 1 + i as u16;

            if item.action.is_none() {
                buf.set_string(
                    drop_x + 1,
                    y,
                    "─".repeat((width - 2) as usize),
                    theme.dropdown_bg(),
                );
                continue;
            }

            let style = if i == self.active_item {
                theme.dropdown_item_selected()
            } else {
                theme.dropdown_item()
            };

            for dx in 1..width - 1 {
                buf.get_mut(drop_x + dx, y).set_style(style);
            }

            buf.set_string(drop_x + 2, y, &item.label, style);
            if let Some(shortcut) = &item.shortcut {
                buf.set_string(
                    drop_x + width - shortcut.len() as u16 - 2,
                    y,
                    shortcut,
                    style,
                );
            }
        }
    }

    pub fn next_menu(&mut self) {
        if let Some(i) = self.active_menu {
            self.active_menu = Some((i + 1) % self.menus.len());
            self.active_item = 0;
        }
    }

    pub fn prev_menu(&mut self) {
        if let Some(i) = self.active_menu {
            self.active_menu = Some(if i == 0 { self.menus.len() - 1 } else { i - 1 });
            self.active_item = 0;
        }
    }

    pub fn next_item(&mut self) {
        if let Some(i) = self.active_menu {
            let items = &self.menus[i].items;
            let mut n = (self.active_item + 1) % items.len();
            while n < items.len() && items[n].action.is_none() {
                n = (n + 1) % items.len();
            }
            self.active_item = n;
        }
    }

    pub fn prev_item(&mut self) {
        if let Some(i) = self.active_menu {
            let items = &self.menus[i].items;
            let len = items.len();
            let mut p = if self.active_item == 0 {
                len - 1
            } else {
                self.active_item - 1
            };
            while items[p].action.is_none() {
                p = if p == 0 { len - 1 } else { p - 1 };
            }
            self.active_item = p;
        }
    }

    pub fn set_security_confirmation_status(&mut self, required: bool) {
        // Update Require Confirm label to show status [X] or [ ]
        if let Some(menu) = self.menus.iter_mut().find(|m| m.label == "Security") {
            if let Some(item) = menu
                .items
                .iter_mut()
                .find(|i| i.label.starts_with("Require Confirm"))
            {
                item.label = format!("Require Confirm [{}]", if required { "X" } else { " " });
            }
        }
    }

    pub fn set_restrict_to_cwd_status(&mut self, restricted: bool) {
        // Update Restrict to CWD label to show status [X] or [ ]
        if let Some(menu) = self.menus.iter_mut().find(|m| m.label == "Security") {
            if let Some(item) = menu
                .items
                .iter_mut()
                .find(|i| i.label.starts_with("Restrict to CWD"))
            {
                item.label = format!("Restrict to CWD [{}]", if restricted { "X" } else { " " });
            }
        }
    }

    pub fn set_unsafe_selfmod_status(&mut self, enabled: bool) {
        // Update Unsafe SelfMod label to show status [X] or [ ]
        if let Some(menu) = self.menus.iter_mut().find(|m| m.label == "Security") {
            if let Some(item) = menu
                .items
                .iter_mut()
                .find(|i| i.label.starts_with("Unsafe SelfMod"))
            {
                item.label = format!(
                    "Unsafe SelfMod (Session) [{}]",
                    if enabled { "X" } else { " " }
                );
            }
        }
    }
}
