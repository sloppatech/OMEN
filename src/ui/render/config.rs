use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

use super::text::wrap_text;

pub fn draw_config_buttons(
    frame: &mut Frame,
    area: Rect,
    config_focus: &str,
    config_button_cursor: usize,
    config_restart_required: bool,
    theme: &crate::ui::theme::Theme,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Actions ")
        .title_style(theme.menu_label_active())
        .border_style(if config_focus == "Buttons" {
            theme.border_active()
        } else {
            theme.border_inactive()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(inner);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(rows[0]);

    let labels = ["Save all", "Discard", "Close"];
    for (i, label) in labels.iter().enumerate() {
        let selected = config_focus == "Buttons" && config_button_cursor == i;
        let style = if selected {
            theme.dropdown_item_selected()
        } else {
            theme.text()
        };
        let text = if i == 0 && config_restart_required {
            format!("{}*", label)
        } else {
            (*label).to_string()
        };
        frame.render_widget(
            Paragraph::new(text)
                .alignment(ratatui::layout::Alignment::Center)
                .style(style)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(if selected {
                            theme.border_active()
                        } else {
                            theme.border_inactive()
                        }),
                ),
            cols[i],
        );
    }

    let msg = if config_restart_required {
        "Restart required for storage backend/path changes."
    } else {
        "Changes apply immediately where possible."
    };
    frame.render_widget(
        Paragraph::new(msg)
            .style(theme.text())
            .wrap(Wrap { trim: true }),
        rows[1],
    );
}

pub fn config_is_multiline(field: crate::app_core::state::config_editor::ConfigFieldId) -> bool {
    matches!(
        field,
        crate::app_core::state::config_editor::ConfigFieldId::SecurityAllowedCommands
    )
}

pub struct ConfigEditorDrawState<'a> {
    pub edit_field: Option<&'a crate::app_core::state::config_editor::ConfigFieldId>,
    pub edit_buffer: &'a str,
    pub edit_cursor: usize,
    pub edit_scroll: u16,
}

pub fn draw_config_editor(
    frame: &mut Frame,
    area: Rect,
    state: &ConfigEditorDrawState,
    theme: &crate::ui::theme::Theme,
) {
    if state.edit_field.is_none() {
        return;
    }
    let inner = area;

    let is_multiline = config_is_multiline(*state.edit_field.unwrap());
    let text = state.edit_buffer.to_string();
    let wrapped = wrap_text(&text, inner.width as usize);
    let (v_line, v_col) =
        crate::app_core::input::get_visual_pos(&text, state.edit_cursor, inner.width as usize);

    let mut config_edit_scroll = state.edit_scroll;
    if is_multiline {
        if (v_line as u16) < config_edit_scroll {
            config_edit_scroll = v_line as u16;
        } else if (v_line as u16) >= config_edit_scroll + inner.height {
            config_edit_scroll = (v_line as u16).saturating_sub(inner.height - 1);
        }
        let max_scroll = (wrapped.len() as u16).saturating_sub(inner.height);
        if config_edit_scroll > max_scroll {
            config_edit_scroll = max_scroll;
        }
    } else {
        config_edit_scroll = 0;
    }

    frame.render_widget(
        Paragraph::new(text)
            .style(theme.text())
            .wrap(Wrap { trim: false })
            .scroll((config_edit_scroll, 0)),
        inner,
    );

    if inner.width > 0 && inner.height > 0 {
        let cursor_y = inner.y + (v_line as u16).saturating_sub(config_edit_scroll);
        let cursor_x = inner.x + (v_col as u16).min(inner.width.saturating_sub(1));
        if cursor_y < inner.bottom() {
            frame.set_cursor(cursor_x, cursor_y);
        }
    }
}

pub fn config_field_help(
    field: crate::app_core::state::config_editor::ConfigFieldId,
) -> (&'static str, &'static str) {
    use crate::app_core::state::config_editor::ConfigFieldId;
    match field {
        ConfigFieldId::LlmModel => (
            "LM Studio model identifier used for chat completions.",
            "Enter: pick from detected models.",
        ),
        ConfigFieldId::LlmHost => (
            "LM Studio host to connect to (OpenAI-compatible API).",
            "Enter: edit text. Restart not required.",
        ),
        ConfigFieldId::LlmPort => (
            "LM Studio port to connect to.",
            "Enter: edit number. Restart not required.",
        ),
        ConfigFieldId::LlmProvider => (
            "Backend type: lmstudio | vllm | hosted. Controls whether OMEN uses the LM Studio model-management API.",
            "Left/Right/Enter: cycle lmstudio → vllm → hosted.",
        ),
        ConfigFieldId::LlmTemperature => (
            "Sampling temperature for the model (higher = more creative).",
            "Enter: edit number (e.g. 0.2–1.0).",
        ),
        ConfigFieldId::LlmReasoning => (
            "Toggles the extra reasoning hint in the system prompt.",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::LlmContextLength => (
            "Context length used when loading the model in LM Studio.",
            "Enter: edit number (tokens).",
        ),
        ConfigFieldId::LlmContextMargin => (
            "Safety margin reserved for reply + tool calls (paging uses length - margin).",
            "Enter: edit number (tokens).",
        ),
        ConfigFieldId::LlmContextKeepLast => (
            "How many most-recent messages are always kept in-context.",
            "Enter: edit number.",
        ),
        ConfigFieldId::LlmContextSummarize => (
            "If enabled, OMEN summarizes evicted messages into a running system summary.",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::LlmKvCacheOffload => (
            "Offload KV cache to GPU VRAM when loading the model.",
            "Disable to keep KV cache in system RAM. Takes effect on next model load. Space/Enter: toggle.",
        ),
        ConfigFieldId::StorageBackend => (
            "Select where sessions/messages are stored: local SQLite or remote Postgres.",
            "Left/Right: cycle. Requires restart to reconnect.",
        ),
        ConfigFieldId::StorageSqlitePath => (
            "SQLite database file path (relative paths resolve under ~/.config/omen).",
            "Enter: edit. Requires restart to reopen storage.",
        ),
        ConfigFieldId::StoragePostgresUrl => (
            "Postgres connection URL (use per-user credentials).",
            "Enter: edit. Requires restart to reconnect.",
        ),
        ConfigFieldId::StoragePostgresSchema => (
            "Postgres schema to create tables in (one schema per user recommended).",
            "Enter: edit. Requires restart to reconnect.",
        ),
        ConfigFieldId::StoragePostgresTimeout => (
            "Postgres connect timeout in milliseconds.",
            "Enter: edit. Requires restart to reconnect.",
        ),
        ConfigFieldId::UiShowTree => ("Show/hide the file tree pane.", "Space/Enter: toggle."),
        ConfigFieldId::UiShowArtifacts => ("Show/hide the artifacts pane.", "Space/Enter: toggle."),
        ConfigFieldId::UiShowTerminal => ("Show/hide the terminal pane.", "Space/Enter: toggle."),
        ConfigFieldId::UiShowDebug => ("Show/hide the debug pane.", "Space/Enter: toggle."),
        ConfigFieldId::UiShowHost => (
            "Show/hide LM Studio host info in the status bar.",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::UiTheme => (
            "Theme name loaded from ~/.config/omen/themes/<Theme>.toml.",
            "Enter: pick from themes.",
        ),
        ConfigFieldId::SecurityRequireConfirm => (
            "If enabled, tool calls require confirmation before execution.",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::SecurityRestrictCwd => (
            "If enabled, file read/write/ls are restricted to the current working directory.",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::SecurityAllowedCommands => (
            "Whitelist for `execute_command` (one per line or comma-separated).",
            "Enter: edit (multi-line). Ctrl+Enter: commit.",
        ),
        ConfigFieldId::VectorEnabled => (
            "Enable/disable vector memory (Qdrant + embeddings).",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::VectorQdrantUrl => ("Qdrant base URL.", "Enter: edit."),
        ConfigFieldId::VectorCollection => ("Qdrant collection name used for memory.", "Enter: edit."),
        ConfigFieldId::VectorEmbeddingModel => (
            "Embeddings model served by LM Studio (e.g. nomic-embed).",
            "Enter: edit.",
        ),
        ConfigFieldId::VectorEmbeddingContextLength => (
            "Context length passed to LM Studio when loading the embedding model. Typical values: 512–2048.",
            "Enter: edit number.",
        ),
        ConfigFieldId::VectorTopK => ("How many vector hits to retrieve.", "Enter: edit number."),
        ConfigFieldId::VectorQueryTimeout => (
            "Vector search timeout in milliseconds.",
            "Enter: edit number.",
        ),
        ConfigFieldId::WebEnabled => (
            "Enable/disable web tools (SearXNG search + URL reading).",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::WebSearxngUrl => (
            "Base URL for your SearXNG instance (e.g. http://host:port/searxng).",
            "Enter: edit.",
        ),
        ConfigFieldId::WebTimeout => (
            "HTTP timeout for web search / reading in milliseconds.",
            "Enter: edit number.",
        ),
        ConfigFieldId::WebMinInterval => (
            "Client-side minimum interval between `web_search` calls (helps avoid 429s).",
            "Enter: edit number (try 2500–5000 for slow instances).",
        ),
        ConfigFieldId::WebCacheTtl => (
            "Cache TTL for identical `web_search` calls in milliseconds (reduces load and 429s).",
            "Enter: edit number (0 disables cache).",
        ),
        ConfigFieldId::WebMaxResults => (
            "Default number of results returned by `web_search`.",
            "Enter: edit number (1–25).",
        ),
        ConfigFieldId::WebLanguage => (
            "Optional default search language (e.g. 'en', 'de'). Leave empty for SearXNG default.",
            "Enter: edit text (empty = default).",
        ),
        ConfigFieldId::DocsEmbedToVectorDb => (
            "If enabled, docs ingestion tools may embed docs chunks into Qdrant (when invoked with embed=true).",
            "Space/Enter: toggle.",
        ),
        ConfigFieldId::DocsVectorCollection => (
            "Qdrant collection name used for docs embeddings (source='docs').",
            "Enter: edit.",
        ),
        ConfigFieldId::DocsVectorTopK => (
            "Default number of semantic docs hits returned by `docs_semantic_search`.",
            "Enter: edit number (1–25).",
        ),
        ConfigFieldId::DocsChunkChars => (
            "Docs ingestion chunk size in characters (used for DB rows and embeddings).",
            "Enter: edit number (200–10,000).",
        ),
        ConfigFieldId::DocsMinEmbedLength => (
            "Minimum text length required to embed a docs chunk into Qdrant.",
            "Enter: edit number.",
        ),
        ConfigFieldId::UiLogLevel => (
            "Minimum log level shown in the DEBUG pane: error, warn, info, debug.",
            "Enter: pick from list.",
        ),
        ConfigFieldId::AuxHostHost(_) => (
            "Hostname or IP of this auxiliary LM Studio instance.",
            "Enter: edit.",
        ),
        ConfigFieldId::AuxHostPort(_) => (
            "Port of this auxiliary LM Studio instance.",
            "Enter: edit number.",
        ),
        ConfigFieldId::AuxHostModel(_) => (
            "Model ID to use on this auxiliary host for worker tasks.",
            "Enter: edit.",
        ),
        ConfigFieldId::AuxHostLabel(_) => (
            "Optional human-readable label for this aux host (e.g. '3060').",
            "Enter: edit. Leave blank to remove.",
        ),
        ConfigFieldId::AuxHostRemove(_) => (
            "Remove this auxiliary host from the list.",
            "Enter: remove.",
        ),
        ConfigFieldId::AuxHostAdd => (
            "Add a new auxiliary host entry.",
            "Enter: add with defaults (localhost:1234, empty model).",
        ),
    }
}

pub struct ConfigDetailDrawState<'a> {
    pub config_items: &'a [crate::app_core::state::config_editor::ConfigItem],
    pub cursor: usize,
    pub focus: &'a str,
    pub editing: bool,
}

pub fn draw_config_detail(
    frame: &mut Frame,
    area: Rect,
    state: &ConfigDetailDrawState,
    theme: &crate::ui::theme::Theme,
) {
    let items = state.config_items;
    if items.is_empty() {
        return;
    }

    let selected = items.get(state.cursor);
    let title = selected
        .map(|s| s.key.clone())
        .unwrap_or_else(|| "Details".into());
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" Details: {} ", title))
        .title_style(theme.menu_label_active())
        .border_style(if state.focus == "Editor" {
            theme.border_active()
        } else {
            theme.border_inactive()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .split(inner);

    let (desc, hint) = match selected.map(|s| s.kind) {
        Some(crate::app_core::state::config_editor::ConfigItemKind::Field(f)) => {
            config_field_help(f)
        }
        Some(crate::app_core::state::config_editor::ConfigItemKind::Header) | None => ("", ""),
    };

    let current_value = selected.map(|s| s.value.clone()).unwrap_or_default();
    let header = format!("Current: {}\n\n{}\n\nHint: {}", current_value, desc, hint);
    frame.render_widget(
        Paragraph::new(header)
            .style(theme.text())
            .wrap(Wrap { trim: true }),
        chunks[0],
    );

    if !state.editing {
        frame.render_widget(
            Paragraph::new("")
                .style(theme.text())
                .wrap(Wrap { trim: true }),
            chunks[1],
        );
    }
}

pub struct ConfigListDrawState<'a> {
    pub config_items: &'a [crate::app_core::state::config_editor::ConfigItem],
    pub cursor: usize,
    pub scroll: u16,
    pub focus: &'a str,
}

pub fn draw_config_list(
    frame: &mut Frame,
    area: Rect,
    state: &ConfigListDrawState,
    theme: &crate::ui::theme::Theme,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Config ")
        .title_style(theme.menu_label_active())
        .border_style(if state.focus == "List" {
            theme.border_active()
        } else {
            theme.border_inactive()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let start = state.scroll as usize;
    let list_items: Vec<ListItem> = state
        .config_items
        .iter()
        .enumerate()
        .skip(start)
        .take(inner.height as usize)
        .map(|(i, it)| {
            use crate::app_core::state::config_editor::ConfigItemKind;
            if matches!(it.kind, ConfigItemKind::Header) {
                let text = if it.value.is_empty() {
                    it.key.clone()
                } else {
                    format!("{:<30} {}", it.key, it.value)
                };
                return ListItem::new(text).style(theme.menu_label_active());
            }
            let style = if i == state.cursor {
                if state.focus == "List" {
                    theme.dropdown_item_selected()
                } else {
                    theme.border_active()
                }
            } else {
                theme.text()
            };
            let mut key = it.key.clone();
            if key.len() > 28 {
                key.truncate(28);
                key.push_str("…");
            }
            let line = format!("{:<30} {}", key, it.value);
            ListItem::new(line).style(style)
        })
        .collect();
    frame.render_widget(List::new(list_items).style(theme.text()), inner);
}
