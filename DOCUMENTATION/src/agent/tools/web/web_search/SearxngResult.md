## SearxngResult

**Syntax:**
```rs
struct SearxngResult {
    title: String,
    url: String,
    content: String,
    engines: Vec<String>,
    score: Option<f64>,
}
```

**Description:**
Represents a structured result returned by the SearXNG search engine. It encapsulates the core metadata and content of a single search hit along with its source engines and optional relevance score.

**Parameters:**
- `title` — The title of the search result, defaulting to an empty string if missing.
- `url` — The direct URL to the result, defaulting to an empty string if missing.
- `content` — A snippet or full text content of the result, defaulting to an empty string if missing.
- `engines` — A list of search engines that returned this specific result.
- `score` — An optional floating-point score indicating relevance or quality; present as `None` if no score is available.

**Example:**
```rs
// Example usage in Rust
let result = SearxngResult {
    title: String::from("Rust Programming Language"),
    url: String::from("https://www.rust-lang.org/"),
    content: String::from("The official website of the Rust programming language."),
    engines: vec!["google".to_string(), "duckduckgo".to_string()],
    score: Some(0.95),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearxngResponse](SearxngResponse.md)
- [WebSearchTool](WebSearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
