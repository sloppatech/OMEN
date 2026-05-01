use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ToolLogEntry {
    pub name: String,
    pub elapsed: Option<Duration>,
    pub done: bool,
    pub args: Option<String>,
}
