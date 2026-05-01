/// A single parameter field inside the invoke overlay.
#[derive(Debug, Clone)]
pub struct ParamField {
    pub name: String,
    pub description: String,
    pub type_hint: String,
    pub required: bool,
    pub buffer: String,
    pub cursor: usize,
}

/// A tool available for manual invocation, derived from the ToolRegistry schema list.
#[derive(Debug, Clone)]
pub struct UIToolDef {
    pub name: String,
    pub description: String,
    /// The raw JSON schema object for the tool.
    pub schema: serde_json::Value,
}

impl UIToolDef {
    /// Build a one-line parameter hint from the schema, e.g. `path, content?`.
    pub fn params_hint(&self) -> String {
        let props = self
            .schema
            .get("parameters")
            .or_else(|| {
                self.schema
                    .get("function")
                    .and_then(|f| f.get("parameters"))
            })
            .and_then(|p| p.get("properties"))
            .and_then(|p| p.as_object());
        let required: Vec<&str> = self
            .schema
            .get("parameters")
            .or_else(|| {
                self.schema
                    .get("function")
                    .and_then(|f| f.get("parameters"))
            })
            .and_then(|p| p.get("required"))
            .and_then(|r| r.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();

        match props {
            Some(map) => map
                .keys()
                .map(|k| {
                    if required.contains(&k.as_str()) {
                        k.clone()
                    } else {
                        format!("{}?", k)
                    }
                })
                .collect::<Vec<_>>()
                .join(", "),
            None => String::new(),
        }
    }

    /// Build per-parameter input fields from the schema.
    pub fn build_param_fields(&self) -> Vec<ParamField> {
        let params = self.schema.get("parameters").or_else(|| {
            self.schema
                .get("function")
                .and_then(|f| f.get("parameters"))
        });
        let required: Vec<&str> = params
            .and_then(|p| p.get("required"))
            .and_then(|r| r.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect())
            .unwrap_or_default();
        let props = params
            .and_then(|p| p.get("properties"))
            .and_then(|p| p.as_object());
        match props {
            Some(map) => map
                .iter()
                .map(|(name, schema)| {
                    let description = schema
                        .get("description")
                        .and_then(|d| d.as_str())
                        .unwrap_or("")
                        .to_string();
                    let type_hint = schema
                        .get("type")
                        .and_then(|t| t.as_str())
                        .unwrap_or("string")
                        .to_string();
                    ParamField {
                        name: name.clone(),
                        description,
                        type_hint,
                        required: required.contains(&name.as_str()),
                        buffer: String::new(),
                        cursor: 0,
                    }
                })
                .collect(),
            None => Vec::new(),
        }
    }
}

/// State for the "invoke tool manually" overlay.
#[derive(Debug, Clone)]
pub struct ToolInvokeState {
    pub tool_def: UIToolDef,
    /// One entry per parameter.
    pub fields: Vec<ParamField>,
    /// Which field is currently being edited.
    pub active_field: usize,
    /// Execution error to display.
    pub error: Option<String>,
}

/// State for inspecting a selected tool log entry.
#[derive(Debug, Clone)]
pub struct ToolInspectState {
    pub name: String,
    pub args: String,
    pub status: String,
    pub elapsed_ms: Option<u64>,
}

/// Tracks which tab of the tool pane is active and cursor positions within each tab.
#[derive(Debug, Clone)]
pub struct ToolPaneState {
    /// 0 = Log, 1 = Browse
    pub tab: usize,
    /// Cursor position in the Log tab list.
    pub log_cursor: usize,
    /// Cursor position in the Browse tab list.
    pub browse_cursor: usize,
    /// Available tools from the ToolRegistry (refreshed when pane gains focus).
    pub tools: Vec<UIToolDef>,
    /// Active "invoke tool" overlay, if any.
    pub invoke: Option<ToolInvokeState>,
    /// Active "inspect log entry" overlay, if any.
    pub inspect: Option<ToolInspectState>,
}

impl Default for ToolPaneState {
    fn default() -> Self {
        Self {
            tab: 0,
            log_cursor: 0,
            browse_cursor: 0,
            tools: Vec::new(),
            invoke: None,
            inspect: None,
        }
    }
}
