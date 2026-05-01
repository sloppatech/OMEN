## ConfigFieldId

**Syntax:**
```rs
pub enum ConfigFieldId {
    LlmModel,
    LlmHost,
    LlmPort,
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
    WebUseJinaReader,
    DocsEmbedToVectorDb,
    DocsVectorCollection,
    DocsVectorTopK,
    DocsChunkChars,
    DocsMinEmbedLength,
}
```

**Description:**
Defines unique identifiers for all configurable fields within the application's editor state. It distinguishes between static configuration keys and dynamic parameters associated with specific auxiliary hosts (via the `usize` index).

**Parameters:**
- No direct parameters; however, variants like `AuxHostHost`, `AuxHostPort`, etc., accept a `usize` argument to specify the target host instance in multi-host configurations.

**Returns:**
N/A (Enumeration definition only).

**Example:**
```rs
// Pattern matching on config changes for specific LLM settings
match field_id {
    ConfigFieldId::LlmTemperature => update_temperature(value),
    ConfigFieldId::AuxHostPort(index) => update_host_port(index, value),
    _ => {} // Handle other fields or UI updates
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigFocus](ConfigFocus.md)
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigItem](ConfigItem.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigEditorState](ConfigEditorState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
