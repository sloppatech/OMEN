use anyhow::Result;
use tree_sitter::{Node, Parser};

#[derive(Debug, Clone)]
pub struct AstNitOptions {
    /// Include unnamed (punctuation) nodes. Defaults to false for compactness.
    pub include_unnamed: bool,
    /// Maximum nodes to serialize before truncation.
    pub max_nodes: usize,
    /// Maximum output characters before truncation.
    pub max_output_chars: usize,
    /// Maximum captured leaf text length (identifiers/literals).
    pub max_leaf_text_len: usize,
}

impl Default for AstNitOptions {
    fn default() -> Self {
        Self {
            include_unnamed: false,
            max_nodes: 50_000,
            max_output_chars: 200_000,
            max_leaf_text_len: 80,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AstNitStats {
    pub nodes_emitted: usize,
    pub truncated_by_nodes: bool,
    pub truncated_by_chars: bool,
}

/// Serialize Rust source into a compact, deterministic, LLM-friendly tree string.
///
/// This is intentionally conservative and stable: it favors determinism and bounded size.
/// It is *AST(NIT)-inspired* and can be iterated toward the paper's exact scheme later.
pub fn serialize_rust_ast_nit(
    source: &str,
    options: AstNitOptions,
) -> Result<(String, AstNitStats)> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::language())?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| anyhow::anyhow!("Failed to parse Rust source"))?;

    let mut out = String::new();
    let mut stats = AstNitStats {
        nodes_emitted: 0,
        truncated_by_nodes: false,
        truncated_by_chars: false,
    };

    emit_node(
        tree.root_node(),
        source.as_bytes(),
        &options,
        &mut stats,
        &mut out,
    )?;

    if out.len() > options.max_output_chars {
        out.truncate(options.max_output_chars);
        stats.truncated_by_chars = true;
    }

    Ok((out, stats))
}

fn emit_node(
    node: Node<'_>,
    source: &[u8],
    options: &AstNitOptions,
    stats: &mut AstNitStats,
    out: &mut String,
) -> Result<()> {
    if stats.nodes_emitted >= options.max_nodes {
        stats.truncated_by_nodes = true;
        return Ok(());
    }

    if !options.include_unnamed && !node.is_named() {
        return Ok(());
    }

    stats.nodes_emitted += 1;

    out.push('(');
    out.push_str(node.kind());

    // Capture lexemes for identifier/literal-like leaves to preserve key lexical detail.
    if node.child_count() == 0 || is_lexeme_node(node.kind()) {
        if let Ok(text) = node.utf8_text(source) {
            let compact = compact_leaf_text(text, options.max_leaf_text_len);
            if !compact.is_empty() && compact != node.kind() {
                out.push(' ');
                out.push('"');
                out.push_str(&escape_quotes(&compact));
                out.push('"');
            }
        }
    }

    let mut cursor = node.walk();
    let mut any_child = false;
    for child in node.children(&mut cursor) {
        if !options.include_unnamed && !child.is_named() {
            continue;
        }
        if stats.nodes_emitted >= options.max_nodes {
            stats.truncated_by_nodes = true;
            break;
        }
        any_child = true;
        out.push(' ');
        emit_node(child, source, options, stats, out)?;
        if out.len() >= options.max_output_chars {
            stats.truncated_by_chars = true;
            break;
        }
    }

    if any_child && out.len() >= options.max_output_chars {
        stats.truncated_by_chars = true;
    }

    out.push(')');
    Ok(())
}

fn is_lexeme_node(kind: &str) -> bool {
    matches!(
        kind,
        "identifier"
            | "field_identifier"
            | "type_identifier"
            | "scoped_identifier"
            | "string_literal"
            | "char_literal"
            | "integer_literal"
            | "float_literal"
            | "true"
            | "false"
    )
}

fn compact_leaf_text(text: &str, max_len: usize) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.len() <= max_len {
        compact
    } else {
        let mut s = compact;
        s.truncate(max_len);
        s.push_str("…");
        s
    }
}

fn escape_quotes(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_ast_nit_is_deterministic() {
        let src = r#"
            fn add(a: i32, b: i32) -> i32 { a + b }
        "#;
        let (a, sa) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
        let (b, sb) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
        assert_eq!(a, b);
        assert_eq!(sa.nodes_emitted, sb.nodes_emitted);
    }

    #[test]
    fn rust_ast_nit_contains_identifier_lexemes() {
        let src = r#"fn hello_world() { let x = 1; }"#;
        let (out, _stats) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
        assert!(out.contains("identifier \"hello_world\""));
        assert!(out.contains("identifier \"x\""));
    }

    #[test]
    fn rust_ast_nit_snapshot_small_snippet() {
        let src = r#"fn add(a: i32, b: i32) -> i32 { a + b }"#;
        let (out, stats) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
        assert!(!stats.truncated_by_nodes);
        assert!(!stats.truncated_by_chars);

        // Golden-ish snapshot: this is expected to be stable under our serializer.
        // If tree-sitter-rust changes materially, update this expected string.
        let expected = "(source_file (function_item (identifier \"add\") (parameters (parameter (identifier \"a\") (primitive_type \"i32\")) (parameter (identifier \"b\") (primitive_type \"i32\"))) (primitive_type \"i32\") (block (binary_expression (identifier \"a\") (identifier \"b\")))))";
        assert_eq!(out, expected);
    }
}
