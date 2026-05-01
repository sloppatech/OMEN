use std::path::Path;
use tree_sitter::Parser;

#[derive(Debug, Clone)]
pub struct Chunk {
    pub content: String,
    pub start_line: usize,
    pub end_line: usize,
    #[allow(dead_code)]
    pub symbol_name: Option<String>,
}

pub fn chunk_document(path: &Path, content: &str) -> Vec<Chunk> {
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    match extension {
        "rs" => chunk_rust(content),
        _ => basic_chunk(content),
    }
}

fn chunk_rust(content: &str) -> Vec<Chunk> {
    let mut parser = Parser::new();
    if parser.set_language(&tree_sitter_rust::language()).is_err() {
        return basic_chunk(content);
    }

    let tree = match parser.parse(content, None) {
        Some(t) => t,
        None => return basic_chunk(content),
    };

    let mut chunks = Vec::new();
    collect_chunks(tree.root_node(), content, &mut chunks, 50);

    if chunks.is_empty() {
        chunks = basic_chunk(content);
    }

    chunks
}

fn collect_chunks(
    node: tree_sitter::Node,
    content: &str,
    chunks: &mut Vec<Chunk>,
    max_lines: usize,
) {
    let node_lines = node.end_position().row - node.start_position().row + 1;

    if node_lines <= max_lines {
        let text = node.utf8_text(content.as_bytes()).unwrap_or("");
        if !text.trim().is_empty() {
            let symbol_name = extract_symbol_name(node, content);
            chunks.push(Chunk {
                content: text.to_string(),
                start_line: node.start_position().row + 1,
                end_line: node.end_position().row + 1,
                symbol_name,
            });
        }
        return;
    }

    if is_interesting_node(node) {
        let text = node.utf8_text(content.as_bytes()).unwrap_or("");
        if !text.trim().is_empty() {
            let symbol_name = extract_symbol_name(node, content);
            let collapsed = collapse_body(node, content);
            chunks.push(Chunk {
                content: collapsed,
                start_line: node.start_position().row + 1,
                end_line: node.end_position().row + 1,
                symbol_name,
            });
        }
    }

    for child in node.children(&mut node.walk()) {
        collect_chunks(child, content, chunks, max_lines);
    }
}

fn is_interesting_node(node: tree_sitter::Node) -> bool {
    matches!(
        node.kind(),
        "function_item"
            | "struct_item"
            | "enum_item"
            | "trait_item"
            | "impl_item"
            | "mod_item"
            | "type_item"
            | "const_item"
            | "static_item"
    )
}

fn extract_symbol_name(node: tree_sitter::Node, content: &str) -> Option<String> {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "identifier" || child.kind() == "type_identifier" {
            return child
                .utf8_text(content.as_bytes())
                .ok()
                .map(|s| s.to_string());
        }
    }
    None
}

fn collapse_body(node: tree_sitter::Node, content: &str) -> String {
    let mut result = String::new();
    let mut in_body = false;
    let mut brace_count = 0;

    let text = node.utf8_text(content.as_bytes()).unwrap_or("");
    let lines: Vec<&str> = text.lines().collect();

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if !in_body {
            result.push_str(line);
            result.push('\n');

            if trimmed.contains('{') {
                in_body = true;
                brace_count = 1;

                if i < lines.len() - 1 {
                    result.push_str("    // ...\n");
                }
            }
        } else {
            brace_count += trimmed.matches('{').count();
            brace_count -= trimmed.matches('}').count();

            if brace_count <= 0 {
                in_body = false;
                result.push_str(line);
                result.push('\n');
            }
        }
    }

    result
}

fn basic_chunk(content: &str) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    let max_lines = 40;

    if lines.len() <= max_lines {
        chunks.push(Chunk {
            content: content.to_string(),
            start_line: 1,
            end_line: lines.len(),
            symbol_name: None,
        });
        return chunks;
    }

    for i in (0..lines.len()).step_by(max_lines) {
        let end = (i + max_lines).min(lines.len());
        let chunk = lines[i..end].join("\n");
        if !chunk.trim().is_empty() {
            chunks.push(Chunk {
                content: chunk,
                start_line: i + 1,
                end_line: end,
                symbol_name: None,
            });
        }
        if end == lines.len() {
            break;
        }
    }

    chunks
}
