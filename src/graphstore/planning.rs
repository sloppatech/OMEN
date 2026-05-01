use super::{EdgeKind, GraphStore, NodeRef};

#[derive(Debug, Clone)]
pub struct FilePlanItem {
    pub path: String,
    pub score: i64,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FilePlan {
    pub items: Vec<FilePlanItem>,
}

pub fn extract_query_tokens(query: &str) -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    let mut cur = String::new();
    for ch in query.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            cur.push(ch);
        } else {
            if cur.len() >= 3 && cur.chars().next().unwrap().is_ascii_alphabetic() {
                out.insert(cur.clone());
            }
            cur.clear();
        }
    }
    if cur.len() >= 3 && cur.chars().next().unwrap().is_ascii_alphabetic() {
        out.insert(cur);
    }
    out.into_iter().collect()
}

pub async fn plan_files_for_query(
    store: &dyn GraphStore,
    query: &str,
    seed_files: &[String],
    max_files: usize,
) -> anyhow::Result<FilePlan> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(FilePlan::default());
    }

    let max_files = max_files.clamp(1, 60);

    let tokens = extract_query_tokens(query);
    let mut scores: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    let mut reasons: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();

    for f in seed_files.iter() {
        scores.insert(f.clone(), 10_000);
        reasons
            .entry(f.clone())
            .or_default()
            .push("seed_file".to_string());
    }

    for t in tokens.iter() {
        let hits = store.query_symbols_by_name(t, 50).await.unwrap_or_default();
        for h in hits {
            let entry = scores.entry(h.file_path.clone()).or_insert(0);
            *entry += 1000;
            reasons
                .entry(h.file_path.clone())
                .or_default()
                .push(format!("symbol_match: {}", h.name));
        }
    }

    // One-hop file neighbors via Mod edges.
    let mut neighbor_add: Vec<String> = Vec::new();
    for (f, sc) in scores.clone().into_iter() {
        if sc <= 0 {
            continue;
        }
        let neigh = store
            .neighbors(&NodeRef::File { path: f.clone() }, 200)
            .await
            .unwrap_or_default();
        for (k, n) in neigh {
            if k != EdgeKind::Mod {
                continue;
            }
            if let NodeRef::File { path } = n {
                neighbor_add.push(path);
            }
        }
    }
    for nf in neighbor_add {
        let entry = scores.entry(nf.clone()).or_insert(0);
        *entry += 200;
        reasons
            .entry(nf)
            .or_default()
            .push("mod_neighbor".to_string());
    }

    let mut ranked: Vec<(String, i64)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked.truncate(max_files);

    let mut items: Vec<FilePlanItem> = Vec::new();
    for (p, sc) in ranked {
        items.push(FilePlanItem {
            path: p.clone(),
            score: sc,
            reasons: reasons.get(&p).cloned().unwrap_or_default(),
        });
    }

    Ok(FilePlan { items })
}
