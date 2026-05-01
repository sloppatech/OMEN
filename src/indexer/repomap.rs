use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tag {
    pub rel_fname: String,
    pub fname: String,
    pub line: usize,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone)]
pub struct RepoMapConfig {
    pub max_tokens: usize,
    pub map_mul_no_files: usize,
    pub max_context_window: usize,
}

impl Default for RepoMapConfig {
    fn default() -> Self {
        Self {
            max_tokens: 1024,
            map_mul_no_files: 8,
            max_context_window: 128000,
        }
    }
}

pub struct RepoMap {
    client: tokio_postgres::Client,
    schema: String,
}

impl RepoMap {
    pub fn new(client: tokio_postgres::Client, schema: String) -> Self {
        Self { client, schema }
    }

    pub async fn generate(
        &self,
        root: &Path,
        config: &RepoMapConfig,
        mentioned_idents: &HashSet<String>,
        chat_files: &HashSet<String>,
    ) -> Result<String> {
        let tags = self.load_tags().await?;
        let defines = self.build_defines(&tags);
        let references = self.build_references(&tags);

        let all_files: HashSet<String> = tags.iter().map(|t| t.rel_fname.clone()).collect();
        if all_files.is_empty() {
            return Ok(String::new());
        }

        let graph = self.build_graph(&defines, &references, mentioned_idents, chat_files);
        let ranked = self.pagerank(&graph, chat_files);
        let ranked_tags = self.rank_tags(&tags, &ranked, &defines, &references);

        let effective_budget = if chat_files.is_empty() {
            (config.max_tokens * config.map_mul_no_files)
                .min(config.max_context_window.saturating_sub(4096))
        } else {
            config.max_tokens
        };

        let selected = self.select_tags_within_budget(&ranked_tags, effective_budget);
        self.render_map(&selected, root)
    }

    async fn load_tags(&self) -> Result<Vec<Tag>> {
        let rows = self
            .client
            .query(
                &format!(
                    r#"
                SELECT cs.path, cs.symbol_name, cs.kind, cs.line_number
                FROM "{}".code_symbols cs
                ORDER BY cs.path, cs.line_number
                "#,
                    self.schema
                ),
                &[],
            )
            .await?;

        let mut tags = Vec::new();
        for row in rows {
            tags.push(Tag {
                rel_fname: row.get(0),
                fname: row.get(0),
                line: row.get::<_, i32>(3) as usize,
                name: row.get(1),
                kind: row.get(2),
            });
        }

        Ok(tags)
    }

    fn build_defines(&self, tags: &[Tag]) -> HashMap<String, HashSet<String>> {
        let mut defines: HashMap<String, HashSet<String>> = HashMap::new();
        for tag in tags {
            defines
                .entry(tag.name.clone())
                .or_default()
                .insert(tag.rel_fname.clone());
        }
        defines
    }

    fn build_references(&self, tags: &[Tag]) -> HashMap<String, Vec<String>> {
        let mut references: HashMap<String, Vec<String>> = HashMap::new();
        for tag in tags {
            references
                .entry(tag.name.clone())
                .or_default()
                .push(tag.rel_fname.clone());
        }
        references
    }

    fn build_graph(
        &self,
        defines: &HashMap<String, HashSet<String>>,
        references: &HashMap<String, Vec<String>>,
        mentioned_idents: &HashSet<String>,
        chat_files: &HashSet<String>,
    ) -> HashMap<String, HashMap<String, f64>> {
        let mut graph: HashMap<String, HashMap<String, f64>> = HashMap::new();

        for (ident, ref_files) in references {
            let def_files = defines.get(ident);
            if def_files.is_none() {
                continue;
            }
            let def_files = def_files.unwrap();

            let mut multiplier = 1.0;
            if mentioned_idents.contains(ident) {
                multiplier *= 10.0;
            }
            if is_meaningful_name(ident) {
                multiplier *= 1.0;
            } else {
                multiplier *= 0.1;
            }
            if def_files.len() > 5 {
                multiplier *= 0.1;
            }

            for ref_file in ref_files {
                let ref_multiplier = if chat_files.contains(ref_file) {
                    multiplier * 50.0
                } else {
                    multiplier
                };

                let weight = ref_multiplier * (ref_files.len() as f64).sqrt();

                for def_file in def_files {
                    if ref_file != def_file {
                        graph
                            .entry(ref_file.clone())
                            .or_default()
                            .entry(def_file.clone())
                            .and_modify(|w| *w += weight)
                            .or_insert(weight);
                    }
                }
            }
        }

        graph
    }

    fn pagerank(
        &self,
        graph: &HashMap<String, HashMap<String, f64>>,
        chat_files: &HashSet<String>,
    ) -> HashMap<String, f64> {
        let nodes: Vec<&String> = graph.keys().collect();
        let n = nodes.len();
        if n == 0 {
            return HashMap::new();
        }

        let damping = 0.85;
        let iterations = 50;
        let n_float = n as f64;
        let mut scores: HashMap<String, f64> = nodes
            .iter()
            .map(|n| ((*n).clone(), 1.0 / n_float))
            .collect();

        let mut personalization: HashMap<String, f64> = nodes
            .iter()
            .map(|n| {
                let score = if chat_files.contains(*n) { 10.0 } else { 1.0 };
                ((*n).clone(), score)
            })
            .collect();

        let total_pers: f64 = personalization.values().sum();
        for v in personalization.values_mut() {
            *v /= total_pers;
        }

        // Pre-compute total edge weight per source node — constant across iterations.
        let total_weights: HashMap<&str, f64> = graph
            .iter()
            .map(|(src, edges)| (src.as_str(), edges.values().sum()))
            .collect();

        for _ in 0..iterations {
            let mut new_scores: HashMap<String, f64> = HashMap::new();

            for node in &nodes {
                let mut score =
                    (1.0 - damping) * personalization.get(*node).copied().unwrap_or(0.0);

                for (src, edges) in graph {
                    if let Some(weight) = edges.get(*node) {
                        let total_weight = *total_weights.get(src.as_str()).unwrap_or(&0.0);
                        if total_weight > 0.0 {
                            score += damping * scores.get(src).copied().unwrap_or(0.0) * weight
                                / total_weight;
                        }
                    }
                }

                new_scores.insert((*node).clone(), score);
            }

            scores = new_scores;
        }

        scores
    }

    fn rank_tags(
        &self,
        tags: &[Tag],
        ranked: &HashMap<String, f64>,
        _defines: &HashMap<String, HashSet<String>>,
        _references: &HashMap<String, Vec<String>>,
    ) -> Vec<(Tag, f64)> {
        // Use borrowed &str keys to avoid string allocations on every insert/lookup.
        let mut ranked_defs: HashMap<(&str, &str), f64> = HashMap::new();

        for tag in tags {
            let file_rank = ranked.get(&tag.rel_fname).copied().unwrap_or(0.0);
            let key = (tag.rel_fname.as_str(), tag.name.as_str());
            ranked_defs
                .entry(key)
                .and_modify(|v| *v += file_rank)
                .or_insert(file_rank);
        }

        let mut result: Vec<(Tag, f64)> = tags
            .iter()
            .map(|tag| {
                let score = ranked_defs
                    .get(&(tag.rel_fname.as_str(), tag.name.as_str()))
                    .copied()
                    .unwrap_or(0.0);
                (tag.clone(), score)
            })
            .collect();

        result.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        result
    }

    fn select_tags_within_budget(
        &self,
        ranked_tags: &[(Tag, f64)],
        max_tokens: usize,
    ) -> Vec<(Tag, f64)> {
        let mut selected = Vec::new();
        let mut token_count = 0;

        for (tag, score) in ranked_tags {
            let tag_tokens = estimate_tokens(&format!(
                "{} {} [{}] (line {})\n",
                tag.rel_fname, tag.name, tag.kind, tag.line
            ));
            if token_count + tag_tokens > max_tokens {
                break;
            }
            selected.push((tag.clone(), *score));
            token_count += tag_tokens;
        }

        selected
    }

    fn render_map(&self, selected: &[(Tag, f64)], root: &Path) -> Result<String> {
        let mut map = String::new();
        let mut current_file = String::new();

        for (tag, _score) in selected {
            if tag.rel_fname != current_file {
                current_file = tag.rel_fname.clone();
                let full_path = root.join(&current_file);
                let display = full_path.to_string_lossy();
                map.push_str(&format!("\n{}:\n", display));
            }
            map.push_str(&format!(
                "  {} {} (line {})\n",
                tag.kind, tag.name, tag.line
            ));
        }

        Ok(map)
    }
}

fn is_meaningful_name(name: &str) -> bool {
    if name.len() < 3 {
        return false;
    }

    if name.starts_with('_') {
        return false;
    }

    let has_upper = name.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = name.chars().any(|c| c.is_ascii_lowercase());
    let has_underscore = name.contains('_');
    let has_kebab = name.contains('-');

    (has_upper && has_lower) || has_underscore || has_kebab
}

fn estimate_tokens(text: &str) -> usize {
    let words = text.split_whitespace().count();
    (words as f64 * 1.3) as usize
}
