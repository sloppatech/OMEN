// Helper to convert arbitrary Markdown content into a table-aware string
pub fn markdown_to_table_friendly_string(content: &str) -> String {
    let mut options = pulldown_cmark::Options::empty();
    options.insert(pulldown_cmark::Options::ENABLE_TABLES);

    // If it's a table, we want to ensure it's formatted
    let mut output = String::new();
    let parser = pulldown_cmark::Parser::new_ext(content, options);

    // We could potentially use a custom pulldown_cmark::html::push_html
    // but here we just need to ensure standard markdown tables are rendered.
    // The current issue seems to be how OMEN handles the raw string
    // when exporting to markdown.

    pulldown_cmark::html::push_html(&mut output, parser);
    output
}
