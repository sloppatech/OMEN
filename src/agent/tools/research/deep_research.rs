/// Direct (no semaphore) LLM call to a specific host config.
async fn do_llm_complete(llm: &crate::config::LlmConfig, messages: &[serde_json::Value]) -> Result<String> {
    let url = format!("http://{}:{}/v1/chat/completions", llm.host, llm.port);
    let body = serde_json::json!({
        "model": llm.model,
        "messages": messages,
        "temperature": llm.temperature,
        "stream": false
    });
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let resp = client.post(&url).json(&body).send().await?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(anyhow::anyhow!("LLM returned {}: {}", status, text));
    }
    let json: serde_json::Value = resp.json().await?;
    Ok(json["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string())
}

/// Routes to the worker host if configured, falls back to primary on error.
async fn research_llm_complete(config: &Config, messages: Vec<serde_json::Value>) -> Result<String> {
    let worker = worker_llm_config(config);
    match do_llm_complete(&worker, &messages).await {
        Ok(s) => Ok(s),
        Err(e) => {
            if worker.host != config.llm.host || worker.port != config.llm.port {
                do_llm_complete(&config.llm, &messages).await
            } else {
                Err(e)
            }
        }
    }
}

async fn generate_sub_queries(config: &Config, topic: &str, max_queries: usize) -> Result<Vec<String>> {
    let prompt = format!(
        "You are a research assistant. Generate exactly {} distinct web search queries to thoroughly \
         research the following topic. Output one query per line, no numbering, no explanations.\n\nTopic: {}",
        max_queries, topic
    );
    let messages = vec![serde_json::json!({"role": "user", "content": prompt})];
    let raw = research_llm_complete(config, messages).await?;
    let queries: Vec<String> = raw
        .lines()
        .map(|l| {
            // Strip common list prefixes like \"1. \", \"- \", \"* \"
            let l = l.trim();
            let l = l.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-' || c == '*' || c == ')');
            l.trim().to_string()
        })
        .filter(|l| !l.is_empty())
        .take(max_queries)
        .collect();
    Ok(queries)
}

async fn summarize_source(config: &Config, url: &str, content: &str, topic: &str) -> Result<String> {
    let prompt = format!(
        "You are a research assistant. Given the following content from {url}, \
         extract and summarize the key information relevant to: {topic}\n\n\
         Be concise. Focus on facts, data, and specific claims.\n\n---\n{content}"
    );
    let messages = vec![serde_json::json!({"role": "user", "content": prompt})];
    research_llm_complete(config, messages).await
}

async fn synthesize_report(config: &Config, topic: &str, summaries: &[(String, String)]) -> Result<String> {
    let sources_text: String = summaries
        .iter()
        .enumerate()
        .map(|(i, (url, summary))| format!("### Source {} ({})\n{}\n", i + 1, url, summary))
        .collect::<Vec<_>>()
        .join("\n");

    let prompt = format!(
        "You are a research analyst. Based on the source summaries below, write a comprehensive, \
         well-structured research report on the following topic.\n\n\
         Topic: {topic}\n\n\
         Include key findings, conflicting information (if any), and a conclusion. \
         Cite sources by number where relevant.\n\n{sources_text}"
    );
    let messages = vec![serde_json::json!({"role": "user", "content": prompt})];
    research_llm_complete(config, messages).await
}

pub struct DeepResearchTool;

#[async_trait]
impl Tool for DeepResearchTool {
    fn name(&self) -> &str { "deep_research" }
    fn description(&self) -> &str {
        "Conduct deep research on a topic using a gpt-researcher-style orchestration loop: \
         generates multiple sub-queries, searches the web in parallel, reads the top sources, \
         summarizes each, and synthesizes a final report. Requires web.enabled=true."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "topic": {
                    "type": "string",
                    "description": "The research topic or question to investigate."
                },
                "max_sub_queries": {
                    "type": "integer",
                    "description": "Override for the number of sub-queries to generate (defaults to research.max_sub_queries config)."
                },
                "max_sources": {
                    "type": "integer",
                    "description": "Override for the maximum number of sources to read (defaults to research.max_sources config)."
                }
            },
            "required": ["topic"]
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.web.enabled {
            return Err(anyhow::anyhow!("Web tools are disabled (web.enabled=false). Enable web access to use deep_research."));
        }

        let topic = args["topic"].as_str().ok_or_else(|| anyhow::anyhow!("Missing topic"))?;
        let max_sub_queries = args["max_sub_queries"]
            .as_u64()
            .map(|v| v as usize)
            .unwrap_or(config.research.max_sub_queries)
            .clamp(1, 10);
        let max_sources = args["max_sources"]
            .as_u64()
            .map(|v| v as usize)
            .unwrap_or(config.research.max_sources)
            .clamp(1, 20);

        // Step 1: Generate sub-queries
        let sub_queries = generate_sub_queries(config, topic, max_sub_queries).await
            .unwrap_or_else(|_| vec![topic.to_string()]);

        // Step 2: Search all sub-queries in parallel
        let search_tool = WebSearchTool;
        let search_futures: Vec<_> = sub_queries.iter().map(|q| {
            let args = serde_json::json!({ "query": q });
            search_tool.execute(args, security, config)
        }).collect();
        let search_results = futures::future::join_all(search_futures).await;

        // Step 3: Extract unique URLs from search results
        let mut seen_urls: HashSet<String> = HashSet::new();
        let mut urls: Vec<String> = Vec::new();
        for result in search_results.into_iter().flatten() {
            for line in result.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("http") {
                    let url = trimmed.split_whitespace().next().unwrap_or(trimmed).to_string();
                    if seen_urls.insert(url.clone()) {
                        urls.push(url);
                        if urls.len() >= max_sources {
                            break;
                        }
                    }
                }
                if urls.len() >= max_sources { break; }
            }
            if urls.len() >= max_sources { break; }
        }

        if urls.is_empty() {
            return Ok(format!("No sources found for topic: {}", topic));
        }

        // Step 4: Read all sources in parallel (truncated)
        let read_tool = ReadUrlTool;
        let read_futures: Vec<_> = urls.iter().map(|url| {
            let args = serde_json::json!({
                "url": url,
                "max_chars": config.research.max_source_chars
            });
            read_tool.execute(args, security, config)
        }).collect();
        let read_results = futures::future::join_all(read_futures).await;

        // Step 5: Summarize each source sequentially (avoids flooding the LLM gate)
        let mut summaries: Vec<(String, String)> = Vec::new();
        for (url, content_result) in urls.iter().zip(read_results.into_iter()) {
            let content = match content_result {
                Ok(c) => c,
                Err(_) => continue,
            };
            let summary = summarize_source(config, url, &content, topic).await
                .unwrap_or_else(|_| "(summary failed)".to_string());
            summaries.push((url.clone(), summary));
        }

        if summaries.is_empty() {
            return Ok(format!("Could not read any sources for topic: {}", topic));
        }

        // Step 6: Synthesize final report
        let report = synthesize_report(config, topic, &summaries).await?;

        let source_list: String = summaries.iter().enumerate()
            .map(|(i, (url, _))| format!("{}. {}", i + 1, url))
            .collect::<Vec<_>>()
            .join("\n");

        Ok(format!(
            "# Deep Research Report: {}\n\n{}\n\n---\n## Sources\n{}",
            topic, report, source_list
        ))
    }
}

