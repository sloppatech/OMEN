#[derive(Deserialize, Debug, Clone)]
struct SearxngResponse {
    #[serde(default)]
    results: Vec<SearxngResult>,
}

#[derive(Deserialize, Debug, Clone)]
struct SearxngResult {
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    engines: Vec<String>,
    #[serde(default)]
    score: Option<f64>,
}

pub struct WebSearchTool;
#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str { "web_search" }
    fn description(&self) -> &str { "Search the web using a SearXNG instance (self-hosted metasearch). Returns a concise list of results with titles, URLs, and snippets." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "query": { "type": "string", "description": "Search query." },
                "searxng_url": { "type": "string", "description": "Override SearXNG base URL (defaults to config.web.searxng_url)." },
                "max_results": { "type": "integer", "description": "Maximum number of results to return (defaults to config)." },
                "language": { "type": "string", "description": "Optional language code (e.g. 'en', 'de'). Overrides config." },
                "categories": { "type": "string", "description": "Optional SearXNG categories (comma-separated), e.g. 'general,science'." },
                "time_range": { "type": "string", "description": "Optional time range filter (SearXNG), e.g. 'day', 'week', 'month', 'year'." }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.web.enabled {
            return Err(anyhow::anyhow!("Web tools are disabled in config (web.enabled=false)."));
        }

        let state = WEB_SEARCH_STATE.get_or_init(|| Mutex::new(WebSearchState::default()));

        let query = args["query"].as_str().ok_or_else(|| anyhow::anyhow!("Missing query"))?;
        let max_results = args["max_results"]
            .as_u64()
            .map(|v| v as usize)
            .unwrap_or(config.web.max_results)
            .clamp(1, 25);

        let language = args["language"]
            .as_str()
            .map(|s| s.to_string())
            .or_else(|| config.web.language.clone());

        let categories = args["categories"].as_str().map(|s| s.to_string());
        let time_range = args["time_range"].as_str().map(|s| s.to_string());

        let searxng_base = args["searxng_url"]
            .as_str()
            .unwrap_or(config.web.searxng_url.as_str());
        let base = searxng_base.trim_end_matches('/');
        let url = format!("{}/search", base);

        // Client-side throttling + small TTL cache to avoid hammering slow/limited instances.
        let cache_key = format!(
            "{}|{}",
            base,
            serde_json::to_string(&args).unwrap_or_default()
        );
        let now = Instant::now();
        if config.web.cache_ttl_ms > 0 {
            let ttl = Duration::from_millis(config.web.cache_ttl_ms);
            if let Some((t, cached)) = state
                .lock()
                .cache
                .get(&cache_key)
                .map(|(t, s)| (*t, s.clone()))
            {
                if now.duration_since(t) <= ttl {
                    return Ok(cached);
                }
            }
        }

        // Respect cooldown/backoff after 429s.
        let cooldown_until = { state.lock().cooldown_until };
        if let Some(until) = cooldown_until {
            let now = Instant::now();
            if until > now {
                tokio::time::sleep(until.duration_since(now)).await;
            }
        }

        let sleep_ms = if config.web.min_interval_ms > 0 {
            let guard = state.lock();
            let min = Duration::from_millis(config.web.min_interval_ms);
            let wait = guard
                .last_request
                .map(|t| min.saturating_sub(now.duration_since(t)))
                .unwrap_or_default();
            drop(guard);
            wait.as_millis() as u64
        } else {
            0
        };
        if sleep_ms > 0 {
            tokio::time::sleep(Duration::from_millis(sleep_ms)).await;
        }
        state.lock().last_request = Some(Instant::now());

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(config.web.timeout_ms))
            .build()?;

        let build_req = || {
            let mut req = client
                .get(url.clone())
                .header(reqwest::header::ACCEPT, "application/json")
                .header(reqwest::header::USER_AGENT, "OMEN/0.1 (SearXNG client)")
                .query(&[("q", query), ("format", "json")]);

            if let Some(lang) = &language {
                req = req.query(&[("language", lang.as_str())]);
            }
            if let Some(cats) = &categories {
                req = req.query(&[("categories", cats.as_str())]);
            }
            if let Some(tr) = &time_range {
                req = req.query(&[("time_range", tr.as_str())]);
            }
            req
        };

        let mut attempt: u32 = 0;
        let resp = loop {
            let resp = build_req().send().await?;
            if resp.status() != reqwest::StatusCode::TOO_MANY_REQUESTS {
                break resp;
            }

            attempt += 1;
            let retry_after_ms = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
                .map(|secs| secs.saturating_mul(1000))
                .unwrap_or(0);

            // Increase cooldown/backoff for subsequent calls.
            {
                let mut guard = state.lock();
                let current = guard.backoff_ms.max(config.web.min_interval_ms).max(1000);
                let next = (current.saturating_mul(2)).min(30_000);
                guard.backoff_ms = next;
                let cool = retry_after_ms.max(next);
                guard.cooldown_until = Some(Instant::now() + Duration::from_millis(cool));
            }

            if attempt >= 2 {
                break resp;
            }

            let cool = retry_after_ms.max(state.lock().backoff_ms.max(1000));
            tokio::time::sleep(Duration::from_millis(cool)).await;
        };

        if !resp.status().is_success() {
            let status = resp.status();
            let headers_dbg = format!(
                "retry-after={:?} server={:?} via={:?}",
                resp.headers().get(reqwest::header::RETRY_AFTER),
                resp.headers().get(reqwest::header::SERVER),
                resp.headers().get(reqwest::header::VIA),
            );
            let body = resp.text().await.unwrap_or_default();
            append_error_log(&format!(
                "[web_search] status={} {} base={} query={:?} body={}",
                status,
                headers_dbg,
                base,
                query,
                body.replace('\n', "\\n")
            ));
            return Err(anyhow::anyhow!(
                "SearXNG returned {}: {}\n(Full body logged to ./error.log)\nHint: if you see 429, lower request rate, increase SearXNG rate limits, or wait briefly before retrying.",
                status,
                body
            ));
        }

        // Reset backoff on success.
        {
            let mut guard = state.lock();
            guard.backoff_ms = 0;
            guard.cooldown_until = None;
        }

        let parsed: SearxngResponse = resp.json().await?;
        let mut out = String::new();
        out.push_str(&format!("Query: {}\n", query));

        if parsed.results.is_empty() {
            out.push_str("No results.\n");
            return Ok(out);
        }

        out.push_str("\nResults:\n");
        for (i, r) in parsed.results.iter().take(max_results).enumerate() {
            let mut snippet = r.content.replace('\n', " ").trim().to_string();
            if snippet.len() > 240 {
                snippet.truncate(240);
                snippet.push_str("…");
            }
            let engines = if r.engines.is_empty() {
                String::new()
            } else {
                format!(" ({})", r.engines.join(", "))
            };
            let score = r.score.map(|s| format!(" score={:.2}", s)).unwrap_or_default();
            out.push_str(&format!(
                "{:>2}. {}{}\n    {}\n    {}\n",
                i + 1,
                r.title.trim(),
                engines,
                r.url.trim(),
                if snippet.is_empty() { score } else { format!("{}{}", snippet, score) }
            ));
        }

        // Store in cache (best-effort).
        if config.web.cache_ttl_ms > 0 {
            let mut guard = state.lock();
            guard.cache.insert(cache_key, (Instant::now(), out.clone()));
            if guard.cache.len() > 64 {
                // Evict the single oldest entry (we insert one at a time, so at most one over).
                if let Some(key) = guard.cache.iter().min_by_key(|(_, (t, _))| *t).map(|(k, _)| k.clone()) {
                    guard.cache.remove(&key);
                }
            }
        }

        Ok(out)
    }
}

