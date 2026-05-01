use crate::ui::theme;
use ratatui::{
    buffer::Buffer as TuiBuf,
    layout::Rect,
    widgets::{Block, Borders, Widget},
};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    File,
    Dir { expanded: bool },
}

#[derive(Debug, Clone)]
pub struct Node {
    pub path: PathBuf,
    pub name: String,
    pub kind: NodeKind,
    pub depth: usize,
}

pub struct TreeView {
    pub root: PathBuf,
    pub nodes: Vec<Node>,
    pub cursor: usize,
    pub scroll: usize,
}

impl TreeView {
    pub fn new(root: PathBuf) -> Self {
        let mut tv = Self {
            root: root.clone(),
            nodes: Vec::new(),
            cursor: 0,
            scroll: 0,
        };
        tv.refresh();
        tv
    }

    pub fn refresh(&mut self) {
        let expanded_paths: Vec<PathBuf> = self
            .nodes
            .iter()
            .filter_map(|n| {
                if let NodeKind::Dir { expanded: true } = n.kind {
                    Some(n.path.clone())
                } else {
                    None
                }
            })
            .collect();

        self.nodes.clear();
        self.scan_dir(&self.root.clone(), 0, &expanded_paths);

        if self.cursor >= self.nodes.len() {
            self.cursor = self.nodes.len().saturating_sub(1);
        }
        if self.scroll >= self.nodes.len() {
            self.scroll = self.nodes.len().saturating_sub(1);
        }
    }

    fn scan_dir(&mut self, path: &Path, depth: usize, expanded_paths: &[PathBuf]) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(".")
            .to_string();

        let is_dir = path.is_dir();
        let expanded = expanded_paths.contains(&path.to_path_buf()) || depth == 0;

        self.nodes.push(Node {
            path: path.to_path_buf(),
            name: name.clone(),
            kind: if is_dir {
                NodeKind::Dir { expanded }
            } else {
                NodeKind::File
            },
            depth,
        });

        if is_dir && expanded {
            if let Ok(entries) = fs::read_dir(path) {
                let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
                entries.sort_by_key(|e| e.path());

                for entry in entries {
                    let entry_path = entry.path();
                    let entry_name = entry_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();

                    if entry_name.starts_with('.') && depth > 0 {
                        continue;
                    } // Skip hidden

                    if entry_path.is_dir() {
                        self.scan_dir(&entry_path, depth + 1, expanded_paths);
                    } else {
                        self.nodes.push(Node {
                            path: entry_path,
                            name: entry_name,
                            kind: NodeKind::File,
                            depth: depth + 1,
                        });
                    }
                }
            }
        }
    }

    pub fn selected_node(&self) -> Option<&Node> {
        self.nodes.get(self.cursor)
    }

    pub fn toggle(&mut self) {
        if let Some(node) = self.nodes.get(self.cursor) {
            if let NodeKind::Dir { expanded } = node.kind {
                let path = node.path.clone();
                let mut expanded_paths: Vec<PathBuf> = self
                    .nodes
                    .iter()
                    .filter_map(|n| {
                        if let NodeKind::Dir { expanded: true } = n.kind {
                            Some(n.path.clone())
                        } else {
                            None
                        }
                    })
                    .collect();

                if expanded {
                    expanded_paths.retain(|p| p != &path);
                } else {
                    expanded_paths.push(path);
                }

                self.nodes.clear();
                self.scan_dir(&self.root.clone(), 0, &expanded_paths);
                if self.cursor >= self.nodes.len() {
                    self.cursor = self.nodes.len().saturating_sub(1);
                }
            }
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor + 1 < self.nodes.len() {
            self.cursor += 1;
        }
    }

    pub fn draw(&mut self, area: Rect, buf: &mut TuiBuf, focused: bool, theme: &theme::Theme) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Files ")
            .border_style(if focused {
                theme.border_active()
            } else {
                theme.border_inactive()
            });

        let inner = block.inner(area);
        block.render(area, buf);

        // Keep the cursor visible within the viewport.
        let visible_rows = inner.height as usize;
        if visible_rows == 0 {
            self.scroll = 0;
        } else {
            if self.cursor < self.scroll {
                self.scroll = self.cursor;
            } else if self.cursor >= self.scroll + visible_rows {
                self.scroll = self.cursor.saturating_sub(visible_rows.saturating_sub(1));
            }

            if self.scroll >= self.nodes.len() {
                self.scroll = self.nodes.len().saturating_sub(1);
            }
        }

        for (i, node) in self.nodes.iter().enumerate().skip(self.scroll) {
            let y = inner.y + (i - self.scroll) as u16;
            if y >= inner.bottom() {
                break;
            }

            let is_selected = i == self.cursor;
            let style = if is_selected && focused {
                theme.dropdown_item_selected()
            } else if is_selected {
                theme.border_active()
            } else {
                theme.text()
            };

            let indent = "  ".repeat(node.depth);
            let icon = match node.kind {
                NodeKind::File => "  ",
                NodeKind::Dir { expanded: true } => "▼ ",
                NodeKind::Dir { expanded: false } => "▶ ",
            };

            let text = format!("{}{}{}", indent, icon, node.name);
            buf.set_stringn(inner.x, y, &text, inner.width as usize, style);
        }
    }
}
