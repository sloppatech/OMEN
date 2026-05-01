use crate::app::App;
use crate::app_core::state::focus::Focus;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{layout::Rect, Frame};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DocsIngestField {
    Root,
    Crate,
}

#[derive(Clone, Debug)]
pub(crate) enum DocsDirEntry {
    UseThisFolder,
    ParentFolder { path: PathBuf },
    Subdir { name: String, path: PathBuf },
}

#[derive(Clone, Debug)]
pub(crate) struct DocsIngestPickerState {
    pub(crate) cwd: PathBuf,
    pub(crate) entries: Vec<DocsDirEntry>,
    pub(crate) cursor: usize,
    pub(crate) scroll: u16,
    pub(crate) error: Option<String>,
}

impl App {
    pub(crate) fn draw_docs_ingest_overlay(&self, area: Rect, frame: &mut Frame) {
        let active_field = match self.docs_ingest_field {
            DocsIngestField::Root => "root",
            DocsIngestField::Crate => "crate",
        };
        crate::ui::render::draw_docs_ingest_overlay(
            frame,
            area,
            &self.docs_ingest_root_buffer,
            &self.docs_ingest_crate_buffer,
            &self.docs_ingest_scope,
            self.docs_ingest_embed,
            self.config.vectordb.enabled && self.config.docs.embed_to_vectordb,
            self.qdrant_healthy,
            self.docs_ingest_status.as_deref(),
            active_field,
            self.docs_ingest_running,
            self.docs_ingest_files_done,
            self.docs_ingest_files_total,
            &self.docs_ingest_current_file,
            self.frame_count,
            &self.theme_manager.active_theme,
        );

        if let Some(picker) = &self.docs_ingest_picker {
            let cwd = picker.cwd.to_string_lossy();
            let options: Vec<String> = picker
                .entries
                .iter()
                .map(|e| match e {
                    DocsDirEntry::UseThisFolder => "[Use this folder]".to_string(),
                    DocsDirEntry::ParentFolder { .. } => "..".to_string(),
                    DocsDirEntry::Subdir { name, .. } => format!("{}/", name),
                })
                .collect();
            crate::ui::render::draw_docs_root_picker_overlay(
                frame,
                area,
                &cwd,
                &options,
                picker.cursor,
                picker.scroll,
                picker.error.as_deref(),
                &self.theme_manager.active_theme,
            );
        }
    }

    pub(crate) fn open_docs_ingest_overlay(&mut self) {
        let fallback = std::env::current_dir().unwrap_or_else(|_| ".".into());
        let mut root = fallback;
        if let Some(node) = self.pane_layout.tree.selected_node() {
            if node.path.is_dir() {
                root = node.path.clone();
            } else if let Some(parent) = node.path.parent() {
                root = parent.to_path_buf();
            }
        }
        self.docs_ingest_root_buffer = root.to_string_lossy().to_string();
        self.docs_ingest_field = DocsIngestField::Root;
        self.docs_ingest_status = Some("Ready.".to_string());
        self.docs_ingest_picker = None;
        self.docs_ingest_running = false;
        // Set self.focus directly so the menu handler's guard sees the updated value
        // immediately (ui_set_focus publishes async; self.focus isn't synced until next tick).
        self.focus = Focus::DocsIngest;
        self.ui_set_focus(Focus::DocsIngest);
    }

    pub(crate) fn refresh_docs_ingest_picker(&mut self) {
        let Some(ref mut picker) = self.docs_ingest_picker else {
            return;
        };

        picker.error = None;

        let mut entries: Vec<DocsDirEntry> = Vec::new();
        entries.push(DocsDirEntry::UseThisFolder);
        if let Some(parent) = picker.cwd.parent() {
            entries.push(DocsDirEntry::ParentFolder {
                path: parent.to_path_buf(),
            });
        }

        match std::fs::read_dir(&picker.cwd) {
            Ok(dir) => {
                let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
                for entry in dir.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                            subdirs.push((name.to_string(), path));
                        }
                    }
                }
                subdirs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
                for (name, path) in subdirs {
                    entries.push(DocsDirEntry::Subdir { name, path });
                }
            }
            Err(e) => {
                picker.error = Some(e.to_string());
            }
        }

        picker.entries = entries;
        if picker.cursor >= picker.entries.len() {
            picker.cursor = picker.entries.len().saturating_sub(1);
        }
        // Reset scroll so we don't end up beyond the end after a refresh.
        picker.scroll = picker.scroll.min(picker.cursor as u16);
    }

    pub(crate) fn clamp_docs_ingest_picker_scroll(&mut self, page_size: usize) {
        let Some(ref mut picker) = self.docs_ingest_picker else {
            return;
        };
        let page_size = page_size.max(1);
        let scroll = picker.scroll as usize;
        if picker.cursor < scroll {
            picker.scroll = picker.cursor as u16;
        } else if picker.cursor >= scroll + page_size {
            picker.scroll = (picker.cursor + 1 - page_size) as u16;
        }
    }

    pub(crate) async fn handle_docs_ingest_input(&mut self, key: KeyEvent) {
        // When the picker is open, it owns most keys until closed.
        if self.docs_ingest_picker.is_some() {
            let page = 12usize;
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('o'))
            {
                self.docs_ingest_picker = None;
                return;
            }
            match key.code {
                KeyCode::Esc => {
                    self.docs_ingest_picker = None;
                    return;
                }
                KeyCode::Up => {
                    if let Some(ref mut picker) = self.docs_ingest_picker {
                        picker.cursor = picker.cursor.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if let Some(ref mut picker) = self.docs_ingest_picker {
                        if picker.cursor + 1 < picker.entries.len() {
                            picker.cursor += 1;
                        }
                    }
                }
                KeyCode::PageUp => {
                    if let Some(ref mut picker) = self.docs_ingest_picker {
                        picker.cursor = picker.cursor.saturating_sub(page);
                    }
                }
                KeyCode::PageDown => {
                    if let Some(ref mut picker) = self.docs_ingest_picker {
                        if !picker.entries.is_empty() {
                            picker.cursor = (picker.cursor + page).min(picker.entries.len() - 1);
                        }
                    }
                }
                KeyCode::Backspace => {
                    if let Some(ref mut picker) = self.docs_ingest_picker {
                        if let Some(parent) = picker.cwd.parent() {
                            picker.cwd = parent.to_path_buf();
                            self.refresh_docs_ingest_picker();
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected = self
                        .docs_ingest_picker
                        .as_ref()
                        .and_then(|p| p.entries.get(p.cursor).cloned());
                    match selected {
                        Some(DocsDirEntry::UseThisFolder) => {
                            if let Some(p) = &self.docs_ingest_picker {
                                self.docs_ingest_root_buffer = p.cwd.to_string_lossy().to_string();
                            }
                            self.docs_ingest_picker = None;
                        }
                        Some(DocsDirEntry::ParentFolder { path }) => {
                            if let Some(ref mut picker) = self.docs_ingest_picker {
                                picker.cwd = path;
                            }
                            self.refresh_docs_ingest_picker();
                        }
                        Some(DocsDirEntry::Subdir { path, .. }) => {
                            if let Some(ref mut picker) = self.docs_ingest_picker {
                                picker.cwd = path;
                            }
                            self.refresh_docs_ingest_picker();
                        }
                        None => {}
                    }
                }
                _ => {
                    return;
                }
            }
            self.clamp_docs_ingest_picker_scroll(page);
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('e') => {
                    self.docs_ingest_embed = !self.docs_ingest_embed;
                    return;
                }
                KeyCode::Char('g') => {
                    self.docs_ingest_scope = if self.docs_ingest_scope == "project" {
                        "global".to_string()
                    } else {
                        "project".to_string()
                    };
                    return;
                }
                KeyCode::Char('o') => {
                    // Browse for root directory.
                    let root = self.docs_ingest_root_buffer.trim();
                    let candidate = if root.is_empty() {
                        std::env::current_dir().unwrap_or_else(|_| ".".into())
                    } else {
                        PathBuf::from(root)
                    };
                    let cwd = if candidate.is_dir() {
                        candidate
                    } else {
                        std::env::current_dir().unwrap_or_else(|_| ".".into())
                    };
                    self.docs_ingest_picker = Some(DocsIngestPickerState {
                        cwd,
                        entries: Vec::new(),
                        cursor: 0,
                        scroll: 0,
                        error: None,
                    });
                    self.refresh_docs_ingest_picker();
                    return;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Esc => {
                self.ui_set_focus(Focus::Input);
            }
            KeyCode::Tab => {
                self.docs_ingest_field = match self.docs_ingest_field {
                    DocsIngestField::Root => DocsIngestField::Crate,
                    DocsIngestField::Crate => DocsIngestField::Root,
                };
            }
            KeyCode::Backspace => match self.docs_ingest_field {
                DocsIngestField::Root => {
                    self.docs_ingest_root_buffer.pop();
                }
                DocsIngestField::Crate => {
                    self.docs_ingest_crate_buffer.pop();
                }
            },
            KeyCode::Char(c) => {
                if c.is_control() {
                    return;
                }
                match self.docs_ingest_field {
                    DocsIngestField::Root => self.docs_ingest_root_buffer.push(c),
                    DocsIngestField::Crate => self.docs_ingest_crate_buffer.push(c),
                }
            }
            KeyCode::Enter => {
                if self.docs_ingest_running {
                    self.docs_ingest_status = Some("Ingestion already in progress...".to_string());
                    return;
                }
                let root = self.docs_ingest_root_buffer.trim().to_string();
                let krate = self.docs_ingest_crate_buffer.trim().to_string();
                if root.is_empty() || krate.is_empty() {
                    self.docs_ingest_status = Some("Root and crate must not be empty.".to_string());
                    return;
                }

                let args = serde_json::json!({
                    "root": root,
                    "crate": krate,
                    "scope": self.docs_ingest_scope,
                    "format": "html",
                    "embed": self.docs_ingest_embed
                });
                let tool_call = crate::agent::tools::ToolCall {
                    name: "docs_ingest_directory".to_string(),
                    arguments: args,
                    id: uuid::Uuid::new_v4().to_string(),
                };

                self.docs_ingest_running = true;
                self.docs_ingest_files_done = 0;
                self.docs_ingest_files_total = 0;
                self.docs_ingest_current_file.clear();
                self.docs_ingest_status = Some("Starting...".to_string());
                // Keep focus on DocsIngest so the overlay stays visible with progress
                let archon = self.archon.clone();
                tokio::spawn(async move {
                    let _ = archon
                        .dispatch(crate::app_core::commands::AgentCommand::ExecuteTool {
                            tool_call,
                        })
                        .await;
                });
            }
            _ => {}
        }
    }
}
