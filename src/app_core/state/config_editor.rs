use crate::config::StorageConfig;
use crate::Config;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigFocus {
    List,
    Editor,
    Buttons,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigFieldId {
    LlmModel,
    LlmHost,
    LlmPort,
    LlmProvider,
    LlmTemperature,
    LlmReasoning,
    LlmContextLength,
    LlmContextMargin,
    LlmContextKeepLast,
    LlmContextSummarize,
    LlmKvCacheOffload,
    AuxHostHost(usize),
    AuxHostPort(usize),
    AuxHostModel(usize),
    AuxHostLabel(usize),
    AuxHostRemove(usize),
    AuxHostAdd,
    StorageBackend,
    StorageSqlitePath,
    StoragePostgresUrl,
    StoragePostgresSchema,
    StoragePostgresTimeout,
    UiShowTree,
    UiShowArtifacts,
    UiShowTerminal,
    UiShowDebug,
    UiShowHost,
    UiTheme,
    UiLogLevel,
    SecurityRequireConfirm,
    SecurityRestrictCwd,
    SecurityAllowedCommands,
    VectorEnabled,
    VectorQdrantUrl,
    VectorCollection,
    VectorEmbeddingModel,
    VectorEmbeddingContextLength,
    VectorTopK,
    VectorQueryTimeout,
    WebEnabled,
    WebSearxngUrl,
    WebTimeout,
    WebMinInterval,
    WebCacheTtl,
    WebMaxResults,
    WebLanguage,
    DocsEmbedToVectorDb,
    DocsVectorCollection,
    DocsVectorTopK,
    DocsChunkChars,
    DocsMinEmbedLength,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigItemKind {
    Field(ConfigFieldId),
    Header,
}

pub struct ConfigItem {
    pub key: String,
    pub value: String,
    pub kind: ConfigItemKind,
}

#[derive(Clone, Debug)]
pub struct ConfigPicker {
    pub title: String,
    pub field: ConfigFieldId,
    pub options: Vec<String>,
    pub cursor: usize,
    pub scroll: u16,
}

#[derive(Clone)]
pub struct ConfigEditorState {
    pub cursor: usize,
    pub scroll: u16,
    pub editing: bool,
    pub edit_buffer: String,
    pub edit_cursor: usize,
    pub edit_scroll: u16,
    pub edit_field: Option<ConfigFieldId>,
    pub picker: Option<ConfigPicker>,
    pub focus: ConfigFocus,
    pub button_cursor: usize,
    pub baseline_storage: StorageConfig,
    pub original: Option<Config>,
    pub restart_required: bool,
    pub editor_width: usize,
    pub editor_height: u16,
    pub list_page: usize,
}

impl Default for ConfigEditorState {
    fn default() -> Self {
        Self {
            cursor: 0,
            scroll: 0,
            editing: false,
            edit_buffer: String::new(),
            edit_cursor: 0,
            edit_scroll: 0,
            edit_field: None,
            picker: None,
            focus: ConfigFocus::List,
            button_cursor: 0,
            baseline_storage: StorageConfig::default(),
            original: None,
            restart_required: false,
            editor_width: 80,
            editor_height: 10,
            list_page: 10,
        }
    }
}

impl ConfigEditorState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.cursor = 0;
        self.scroll = 0;
        self.editing = false;
        self.edit_buffer.clear();
        self.edit_cursor = 0;
        self.edit_scroll = 0;
        self.edit_field = None;
        self.picker = None;
        self.focus = ConfigFocus::List;
        self.button_cursor = 0;
    }

    pub fn reset_with_baseline(&mut self, baseline: StorageConfig, config: Config) {
        self.reset();
        self.baseline_storage = baseline;
        self.original = Some(config);
    }
}
