pub struct ScpListTool;

#[async_trait]
impl Tool for ScpListTool {
    fn name(&self) -> &str { "scp_list" }

    fn description(&self) -> &str {
        "List Structured Context Packages (SCP). Prefers DB-backed inventory (Phase 4) and falls back to scanning the output directory (default ./SCP)."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "output_dir": { "type": "string", "description": "Directory containing SCP JSON files. Defaults to './SCP'." },
                "max": { "type": "integer", "description": "Max entries to list (default 50)." }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String> {
        let output_dir_str = args["output_dir"].as_str().unwrap_or("./SCP");
        let max = args["max"].as_u64().unwrap_or(50) as usize;

        // Prefer DB-backed inventory.
        if let Ok(items) = crate::app_core::scp_inventory::list_artifacts_from_config(config, max).await {
            if !items.is_empty() {
                let mut out = String::new();
                out.push_str("SCP list (db):\n\n");
                for (i, a) in items.into_iter().enumerate() {
                    out.push_str(&format!(
                        "{:02}. {}  (rep={}, items={}, source={}, at={})\n",
                        i + 1,
                        a.hash,
                        a.representation,
                        a.item_count,
                        a.source,
                        a.generated_at_rfc3339
                    ));
                }
                return Ok(out);
            }
        }

        let dir = validate_path(output_dir_str, security)?;
        if !dir.exists() {
            return Ok(format!("SCP directory does not exist: {}", dir.display()));
        }

        let mut entries: Vec<(std::path::PathBuf, std::fs::Metadata)> = Vec::new();
        for ent in fs::read_dir(&dir)? {
            let ent = match ent { Ok(e) => e, Err(_) => continue };
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let meta = match ent.metadata() { Ok(m) => m, Err(_) => continue };
            entries.push((p, meta));
        }

        entries.sort_by_key(|(_p, meta)| {
            // newest first
            meta.modified().ok().map(|t| std::cmp::Reverse(t)).unwrap_or_else(|| std::cmp::Reverse(std::time::UNIX_EPOCH))
        });

        if entries.is_empty() {
            return Ok(format!("No SCP files found under {}", dir.display()));
        }

        let mut out = String::new();
        out.push_str(&format!("SCP list: {}\n\n", dir.display()));

        for (i, (p, meta)) in entries.into_iter().take(max).enumerate() {
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown");
            let size = meta.len();
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| chrono::DateTime::<chrono::Utc>::from(t).to_rfc3339_opts(chrono::SecondsFormat::Secs, true).into())
                .unwrap_or_else(|| "unknown".to_string());
            out.push_str(&format!(
                "{:02}. {}  ({} bytes, mtime {})\n",
                i + 1,
                stem,
                size,
                modified
            ));
        }

        Ok(out)
    }
}
