use anyhow::Result;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::path::Path;
use tree_sitter::{Parser, Query, QueryCursor};

#[derive(Debug, Clone)]
pub struct Tag {
    pub name: String,
    pub kind: String,
    pub line: usize,
    pub end_line: usize,
    pub signature: Option<String>,
}

pub fn extract_tags(path: &Path, content: &str) -> Result<Vec<Tag>> {
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    match extension {
        "rs" => extract_rust_tags(content),
        "go" => extract_go_tags(content),
        "c" | "h" | "cpp" | "hpp" | "cc" | "hh" | "ino" => extract_c_tags(content),
        _ => Ok(Vec::new()),
    }
}

pub const RUST_TAG_QUERY: &str = r#"
    (function_item
        name: (identifier) @name
    ) @fn
    (struct_item
        name: (type_identifier) @name
    ) @struct
    (enum_item
        name: (type_identifier) @name
    ) @enum
    (trait_item
        name: (type_identifier) @name
    ) @trait
    (impl_item
        type: (_) @name
    ) @impl
    (mod_item
        name: (identifier) @name
    ) @mod
    (type_item
        name: (type_identifier) @name
    ) @type
    (const_item
        name: (identifier) @name
    ) @const
    (static_item
        name: (identifier) @name
    ) @static
    (macro_definition
        name: (identifier) @name
    ) @macro
"#;

pub fn rust_tag_query_sha256() -> String {
    let mut h = Sha256::new();
    h.update(RUST_TAG_QUERY.as_bytes());
    format!("{:x}", h.finalize())
}

fn extract_rust_tags(content: &str) -> Result<Vec<Tag>> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::language())?;

    let tree = parser
        .parse(content, None)
        .ok_or_else(|| anyhow::anyhow!("Failed to parse Rust file"))?;

    let query = Query::new(&tree_sitter_rust::language(), RUST_TAG_QUERY)?;
    let mut cursor = QueryCursor::new();
    let matches = cursor.matches(&query, tree.root_node(), content.as_bytes());

    let mut tags = Vec::new();
    for m in matches {
        let mut name = None;
        let mut signature = None;
        let mut kind = String::new();
        let mut start_line = 0;
        let mut end_line = 0;
        let mut item_node: Option<tree_sitter::Node> = None;

        for capture in m.captures {
            let node = capture.node;
            let capture_name = query.capture_names()[capture.index as usize];

            match capture_name {
                "fn" | "struct" | "enum" | "trait" | "impl" | "mod" | "type" | "const"
                | "static" => {
                    kind = capture_name.to_string();
                    start_line = node.start_position().row + 1;
                    end_line = node.end_position().row + 1;
                    item_node = Some(node);
                }
                "macro" => {
                    kind = "macro".to_string();
                    start_line = node.start_position().row + 1;
                    end_line = node.end_position().row + 1;
                    item_node = Some(node);
                }
                "name" => {
                    name = Some(node.utf8_text(content.as_bytes())?.to_string());
                }
                _ => {}
            }
        }

        if let Some(n) = item_node {
            signature = rust_item_signature(&n, content);
        }

        if let Some(name) = name {
            tags.push(Tag {
                name,
                kind,
                line: start_line,
                end_line,
                signature,
            });
        }
    }

    Ok(tags)
}

fn rust_item_signature(node: &tree_sitter::Node, content: &str) -> Option<String> {
    // Deterministic best-effort: capture the "header" portion without the body.
    // For functions, prefer slicing from start to the body block start.
    if node.kind() == "function_item" {
        if let Some(body) = node.child_by_field_name("body") {
            let start = node.start_byte();
            let end = body.start_byte().min(node.end_byte());
            if end > start && end <= content.len() {
                let raw = &content[start..end];
                return Some(normalize_sig(raw));
            }
        }
    }

    // Generic fallback: take up to the first '{' or ';' from the node text.
    let raw = node.utf8_text(content.as_bytes()).ok()?;
    let cut = raw.find('{').or_else(|| raw.find(';')).unwrap_or(raw.len());
    let head = raw[..cut].trim();
    if head.is_empty() {
        None
    } else {
        Some(normalize_sig(head))
    }
}

fn normalize_sig(s: &str) -> String {
    // Collapse whitespace deterministically.
    let mut out = String::new();
    let mut prev_space = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

fn extract_go_tags(content: &str) -> Result<Vec<Tag>> {
    let mut tags = Vec::new();

    // Regex for Go functions, types, structs, and interfaces
    let re_func = Regex::new(r"(?m)^func\s+(?:\([^)]+\)\s+)?([a-zA-Z_][a-zA-Z0-9_]*)\s*\(")?;
    let re_type =
        Regex::new(r"(?m)^type\s+([a-zA-Z_][a-zA-Z0-9_]*)\s+(struct|interface|func|type)")?;

    for cap in re_func.captures_iter(content) {
        if let Some(name) = cap.get(1) {
            let line = content[..name.start()].lines().count();
            tags.push(Tag {
                name: name.as_str().to_string(),
                kind: "fn".to_string(),
                line,
                end_line: line,
                signature: None,
            });
        }
    }

    for cap in re_type.captures_iter(content) {
        if let (Some(name), Some(kind_match)) = (cap.get(1), cap.get(2)) {
            let line = content[..name.start()].lines().count();
            let kind = match kind_match.as_str() {
                "struct" => "struct",
                "interface" => "trait",
                _ => "type",
            };
            tags.push(Tag {
                name: name.as_str().to_string(),
                kind: kind.to_string(),
                line,
                end_line: line,
                signature: None,
            });
        }
    }

    Ok(tags)
}

fn extract_c_tags(content: &str) -> Result<Vec<Tag>> {
    let mut tags = Vec::new();

    // Regex for C functions: return_type name(args) { or return_type name(args);
    // This is a simplified regex that covers many common C function patterns.
    let re_func = Regex::new(r"(?m)^(?:\w+\s+)+\*?([a-zA-Z_][a-zA-Z0-9_]*)\s*\([^)]*\)\s*[\{;]")?;
    // Regex for C structs, enums: struct name { or enum name {
    let re_struct_enum = Regex::new(r"(?m)^(struct|enum)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\{")?;
    // Regex for macros: #define name
    let re_macro = Regex::new(r"(?m)^#define\s+([a-zA-Z_][a-zA-Z0-9_]*)")?;

    for cap in re_func.captures_iter(content) {
        if let Some(name) = cap.get(1) {
            let line = content[..name.start()].lines().count();
            tags.push(Tag {
                name: name.as_str().to_string(),
                kind: "fn".to_string(),
                line,
                end_line: line,
                signature: None,
            });
        }
    }

    for cap in re_struct_enum.captures_iter(content) {
        if let (Some(kind_match), Some(name)) = (cap.get(1), cap.get(2)) {
            let line = content[..name.start()].lines().count();
            let kind = kind_match.as_str();
            tags.push(Tag {
                name: name.as_str().to_string(),
                kind: kind.to_string(),
                line,
                end_line: line,
                signature: None,
            });
        }
    }

    for cap in re_macro.captures_iter(content) {
        if let Some(name) = cap.get(1) {
            let line = content[..name.start()].lines().count();
            tags.push(Tag {
                name: name.as_str().to_string(),
                kind: "macro".to_string(),
                line,
                end_line: line,
                signature: None,
            });
        }
    }

    Ok(tags)
}
