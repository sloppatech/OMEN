pub struct DocsSemanticSearchTool;
#[async_trait]
impl Tool for DocsSemanticSearchTool {
    fn name(&self) -> &str { "docs_semantic_search" }
    fn description(&self) -> &str {
        "Semantic search over ingested Rust docs stored in Qdrant (hybrid retrieval companion to docs_search)."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search query." },
                "max_results": { "type": "integer", "description": "Maximum results (default config.docs.vectordb_top_k)." },
                "scope": { "type": "string", "description": "Optional filter: 'global', 'project', or 'any' (default)." },
                "crate": { "type": "string", "description": "Optional filter by crate label (e.g. 'fpc', 'lazarus', or 'module_summaries')." },
                "corpus": { "type": "string", "description": "Optional convenience alias. Use 'module_summaries' to search only the module-summary corpus." }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        let query = args["query"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing query"))?
            .trim();
        if query.is_empty() {
            return Err(anyhow::anyhow!("query must not be empty"));
        }

        if !config.vectordb.enabled {
            return Ok("Vector DB is disabled (vectordb.enabled=false).".to_string());
        }
        if !config.docs.embed_to_vectordb {
            return Ok("Docs embedding is disabled (docs.embed_to_vectordb=false).".to_string());
        }

        let max_results = args["max_results"]
            .as_u64()
            .map(|v| v as usize)
            .unwrap_or(config.docs.vectordb_top_k)
            .clamp(1, 25);

        let scope = args["scope"].as_str().unwrap_or("any");
        let corpus = args["corpus"].as_str().unwrap_or("default").to_ascii_lowercase();
        let crate_filter = args["crate"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                if corpus == "module_summaries" {
                    Some("module_summaries")
                } else {
                    None
                }
            });

        let mut must = vec![serde_json::json!({"key":"source","match":{"value":"docs"}})];
        match scope {
            "global" => must.push(serde_json::json!({"key":"scope","match":{"value":"global"}})),
            "project" => must.push(serde_json::json!({"key":"scope","match":{"value":"project"}})),
            _ => {}
        }
        if let Some(krate) = crate_filter {
            must.push(serde_json::json!({"key":"crate","match":{"value": krate}}));
        }
        let filter = Some(serde_json::json!({ "must": must }));

        let mut cfg = config.vectordb.clone();
        cfg.collection = config.docs.vectordb_collection.clone();
        cfg.top_k = max_results;
        let vdb = crate::vectordb::VectorDb::new(cfg, crate::llm::openai_compat::OpenAiCompatClient::new(config.llm.clone()));

        let hits = vdb.search_generic(query, max_results, filter).await?;
        if hits.is_empty() {
            return Ok("No semantic docs hits (docs collection may be empty; run ingestion).".to_string());
        }

        let mut out = String::new();
        out.push_str(&format!("Semantic docs hits for: {}\n\n", query));
        for (i, h) in hits.iter().enumerate() {
            let krate = h.payload.get("crate").and_then(|v| v.as_str()).unwrap_or("?");
            let path = h.payload.get("path").and_then(|v| v.as_str()).unwrap_or("?");
            let scope = h.payload.get("scope").and_then(|v| v.as_str()).unwrap_or("?");
            let kind = h.payload.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let mut snippet = h.text.trim().replace('\n', " ");
            if snippet.len() > 240 {
                snippet.truncate(240);
                snippet.push_str("…");
            }
            out.push_str(&format!(
                "{:>2}. [{}] {} :: {} {} ({:.3})\n    {}\n",
                i + 1,
                scope,
                krate,
                path,
                kind,
                h.score,
                snippet
            ));
        }
        Ok(out)
    }
}
