use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NodeRef {
    File {
        path: String,
    },
    Symbol {
        file: String,
        name: String,
        line: i64,
        kind: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeKind {
    Contains,
    Ref,
    Call,
    Mod,
}

impl EdgeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EdgeKind::Contains => "contains",
            EdgeKind::Ref => "ref",
            EdgeKind::Call => "call",
            EdgeKind::Mod => "mod",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "contains" => Some(EdgeKind::Contains),
            "ref" => Some(EdgeKind::Ref),
            "call" => Some(EdgeKind::Call),
            "mod" => Some(EdgeKind::Mod),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileNode {
    pub path: String,
    pub lang: String,
    pub cache_key: String,
    pub modified_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolNode {
    pub file_path: String,
    pub name: String,
    pub kind: String,
    pub line: i64,
    pub end_line: i64,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub src: NodeRef,
    pub kind: EdgeKind,
    pub dst: NodeRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImpactNode {
    pub node: NodeRef,
    pub depth: usize,
    pub reason_path: Vec<(EdgeKind, NodeRef)>, // (edge_kind, next_node) from seed
}
