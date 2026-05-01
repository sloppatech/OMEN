pub struct CodebaseSearchTool;
#[async_trait]
impl Tool for CodebaseSearchTool {
    fn name(&self) -> &str { "codebase_search" }
    fn description(&self) -> &str {
        "Search the indexed codebase (requires codebase_index to have been run). \
         Two modes: 'symbol' finds function/struct/trait/enum definitions by name (fast, exact+fuzzy). \
         'text' does BM25 full-text search over code chunks and returns the matching region. \
         Default mode 'both' runs both and merges results. \
         Use this instead of reading whole files to locate definitions or code patterns."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query. For 'symbol': name to look up. For 'text'/'both': terms or code patterns."
                },
                "mode": {
                    "type": "string",
                    "description": "'symbol' (definition lookup), 'text' (BM25 chunk search), or 'both' (default)."
                },
                "path_filter": {
                    "type": "string",
                    "description": "Optional substring to restrict results by file path, e.g. 'src/agent'."
                },
                "max_results": {
                    "type": "integer",
                    "description": "Max results per mode. Defaults to 10."
                }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        let query       = args["query"].as_str().ok_or_else(|| anyhow::anyhow!("Missing query"))?.trim().to_string();
        if query.is_empty() { return Err(anyhow::anyhow!("query must not be empty")); }

        let mode        = args["mode"].as_str().unwrap_or("both");
        let path_filter = args["path_filter"].as_str().unwrap_or("").to_string();
        let max_results = args["max_results"].as_u64().unwrap_or(10).clamp(1, 50) as i64;

        match config.storage.backend {
            crate::config::StorageBackend::Postgres => {
                let (client, schema) = pg_connect(config).await?;
                let mut output = String::new();

                // ── Symbol search ────────────────────────────────────────────
                if mode == "symbol" || mode == "both" {
                    let rows = client.query(
                        &format!(
                            r#"
                            SELECT symbol_name, kind, path, line_number, end_line, signature
                            FROM "{schema}".code_symbols
                            WHERE symbol_name ILIKE $1
                              AND ($3::text = '' OR path ILIKE '%' || $3 || '%')
                            ORDER BY
                                CASE WHEN lower(symbol_name) = lower($2) THEN 0 ELSE 1 END,
                                kind, path, line_number
                            LIMIT $4
                            "#,
                            schema = schema,
                        ),
                        &[
                            &format!("%{}%", query), // $1 fuzzy
                            &query,                   // $2 exact rank
                            &path_filter,             // $3 path filter
                            &max_results,             // $4 limit
                        ],
                    ).await?;

                    if !rows.is_empty() {
                        output.push_str("## Symbols\n");
                        for row in &rows {
                            let name: String        = row.get(0);
                            let kind: String        = row.get(1);
                            let path: String        = row.get(2);
                            let line: i32           = row.get(3);
                            let end_line: i32       = row.get(4);
                            let sig: Option<String> = row.get(5);
                            match sig {
                                Some(s) if !s.is_empty() =>
                                    output.push_str(&format!("{}:{}-{} [{}] {}: {}\n", path, line, end_line, kind, name, s)),
                                _ =>
                                    output.push_str(&format!("{}:{}-{} [{}] {}\n", path, line, end_line, kind, name)),
                            }
                        }
                    }
                }

                // ── Full-text chunk search (BM25 via Postgres FTS) ───────────
                if mode == "text" || mode == "both" {
                    let rows = client.query(
                        &format!(
                            r#"
                            SELECT
                                path,
                                start_line,
                                end_line,
                                ts_headline(
                                    'simple', content,
                                    plainto_tsquery('simple', $1),
                                    'MaxWords=30, MinWords=8, StartSel=, StopSel=, HighlightAll=false'
                                ) AS headline,
                                ts_rank(to_tsvector('simple', content), plainto_tsquery('simple', $1)) AS rank
                            FROM "{schema}".chunks
                            WHERE to_tsvector('simple', content) @@ plainto_tsquery('simple', $1)
                              AND ($3::text = '' OR path ILIKE '%' || $3 || '%')
                            ORDER BY rank DESC
                            LIMIT $2
                            "#,
                            schema = schema,
                        ),
                        &[
                            &query,       // $1
                            &max_results, // $2
                            &path_filter, // $3
                        ],
                    ).await?;

                    if !rows.is_empty() {
                        if !output.is_empty() { output.push('\n'); }
                        output.push_str("## Code chunks\n");
                        for row in &rows {
                            let path: String     = row.get(0);
                            let start: i32       = row.get(1);
                            let end: i32         = row.get(2);
                            let headline: String = row.get(3);
                            output.push_str(&format!("{}:{}-{}: {}\n", path, start, end, headline.trim()));
                        }
                    }
                }

                if output.is_empty() {
                    Ok(format!(
                        "No results for {:?}. If you haven't indexed yet, run codebase_index first.",
                        query
                    ))
                } else {
                    Ok(output)
                }
            }
            crate::config::StorageBackend::Sqlite => {
                Ok("codebase_search requires the Postgres storage backend. Set storage.backend=postgres in your config.".to_string())
            }
        }
    }
}

