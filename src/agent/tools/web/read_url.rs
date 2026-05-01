pub struct ReadUrlTool;
#[async_trait]
impl Tool for ReadUrlTool {
    fn name(&self) -> &str { "read_url" }
    fn description(&self) -> &str { "Fetch and return readable text for a URL. HTML is converted to Markdown-style plain text natively; no external proxy." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "url": { "type": "string", "description": "The URL to fetch (http/https)." },
                "max_chars": { "type": "integer", "description": "Maximum characters to return (defaults to 20000)." }
            },
            "required": ["url"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        if !config.web.enabled {
            return Err(anyhow::anyhow!("Web tools are disabled in config (web.enabled=false)."));
        }

        let url = args["url"].as_str().ok_or_else(|| anyhow::anyhow!("Missing url"))?;
        let max_chars = args["max_chars"].as_u64().unwrap_or(20_000).clamp(1_000, 200_000) as usize;

        let state = WEB_SEARCH_STATE.get_or_init(|| Mutex::new(WebSearchState::default()));
        let cache_key = format!("read|{}|max={}", url, max_chars);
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

        // Respect cooldown/backoff and a minimum interval between web calls.
        let cooldown_until = { state.lock().cooldown_until };
        if let Some(until) = cooldown_until {
            let now = Instant::now();
            if until > now {
                tokio::time::sleep(until.duration_since(now)).await;
            }
        }
        if config.web.min_interval_ms > 0 {
            let wait = {
                let guard = state.lock();
                let min = Duration::from_millis(config.web.min_interval_ms);
                guard
                    .last_request
                    .map(|t| min.saturating_sub(Instant::now().duration_since(t)))
                    .unwrap_or_default()
            };
            if wait > Duration::from_millis(0) {
                tokio::time::sleep(wait).await;
            }
        }
        state.lock().last_request = Some(Instant::now());

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(config.web.timeout_ms))
            .user_agent("Mozilla/5.0 (compatible; OMEN/1.0)")
            .build()?;

        let resp = client.get(url).send().await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            append_error_log(&format!(
                "[read_url] status={} url={:?} body={}",
                status,
                url,
                body.replace('\n', "\\n")
            ));
            if status.as_u16() == 451 {
                return Err(anyhow::anyhow!(
                    "HTTP 451 Unavailable For Legal Reasons: {} — the domain blocks direct access.",
                    url
                ));
            }
            return Err(anyhow::anyhow!("Fetch returned {}: {}", status, body));
        }

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let raw = resp.bytes().await?;

        let text = if content_type.contains("text/html") || content_type.is_empty() {
            // Sniff: if bytes start with '<' it's likely HTML even without content-type
            let looks_html = raw.first().map(|&b| b == b'<').unwrap_or(false)
                || content_type.contains("text/html");
            if looks_html {
                html2text::from_read(raw.as_ref(), 100)
            } else {
                String::from_utf8_lossy(&raw).into_owned()
            }
        } else {
            String::from_utf8_lossy(&raw).into_owned()
        };

        let mut text = text;
        if text.len() > max_chars {
            text.truncate(max_chars);
            text.push_str("\n\n[Truncated]");
        }

        if config.web.cache_ttl_ms > 0 {
            let mut guard = state.lock();
            guard.cache.insert(cache_key, (Instant::now(), text.clone()));
            if guard.cache.len() > 64 {
                let mut items: Vec<_> = guard.cache.iter().map(|(k, (t, _))| (k.clone(), *t)).collect();
                items.sort_by_key(|(_, t)| *t);
                for (k, _) in items.into_iter().take(guard.cache.len().saturating_sub(64)) {
                    guard.cache.remove(&k);
                }
            }
        }

        Ok(text)
    }
}
