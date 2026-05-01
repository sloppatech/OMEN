use std::collections::HashMap;

/// VADER-inspired lexicon-based sentiment scorer.
/// compound is in [-1, +1]; threshold ≥ 0.55 → strongly positive.
pub struct SentimentScore {
    pub compound: f32,
    pub positive: f32,
    pub neutral: f32,
    pub negative: f32,
    pub top_positive_terms: Vec<String>,
    pub top_negative_terms: Vec<String>,
}

pub struct SentimentScorer {
    lexicon: HashMap<&'static str, f32>,
    boosters: HashMap<&'static str, f32>,
    negations: &'static [&'static str],
}

impl SentimentScorer {
    pub fn new() -> Self {
        Self {
            lexicon: build_lexicon(),
            boosters: build_boosters(),
            negations: &[
                "not", "never", "no", "neither", "nor", "cannot", "can't", "won't",
                "isn't", "aren't", "wasn't", "weren't", "doesn't", "don't", "didn't",
                "hardly", "barely", "scarcely",
            ],
        }
    }

    pub fn score(&self, text: &str) -> SentimentScore {
        let tokens: Vec<String> = tokenize(text);
        let n = tokens.len();
        let mut sentiments: Vec<f32> = Vec::with_capacity(n);
        let mut pos_terms: Vec<(f32, String)> = Vec::new();
        let mut neg_terms: Vec<(f32, String)> = Vec::new();

        for (i, token) in tokens.iter().enumerate() {
            let lower = token.to_lowercase();
            let base = match self.lexicon.get(lower.as_str()) {
                Some(&v) => v,
                None => {
                    sentiments.push(0.0);
                    continue;
                }
            };

            // Booster from preceding tokens (up to 3 back)
            let mut boost = 1.0f32;
            let start = i.saturating_sub(3);
            for j in start..i {
                let prev = tokens[j].to_lowercase();
                if let Some(&b) = self.boosters.get(prev.as_str()) {
                    boost *= b;
                }
            }

            // Negation from preceding tokens (up to 3 back)
            let negated = (start..i).any(|j| {
                let prev = tokens[j].to_lowercase();
                self.negations.contains(&prev.as_str())
            });

            let val = if negated { -base * 0.74 } else { base } * boost;
            sentiments.push(val);

            if val > 0.0 {
                pos_terms.push((val, lower));
            } else if val < 0.0 {
                neg_terms.push((val, lower));
            }
        }

        let sum: f32 = sentiments.iter().sum();
        let sq_sum: f32 = sentiments.iter().map(|v| v * v).sum();
        let compound = if sq_sum == 0.0 {
            0.0
        } else {
            sum / (sq_sum + 15.0).sqrt()
        };
        let compound = compound.clamp(-1.0, 1.0);

        let total_abs: f32 = sentiments.iter().map(|v| v.abs()).sum();
        let (pos_sum, neg_sum) = sentiments.iter().fold((0.0f32, 0.0f32), |(p, n), &v| {
            if v > 0.0 { (p + v, n) } else { (p, n + v.abs()) }
        });
        let neutral_count = sentiments.iter().filter(|&&v| v == 0.0).count() as f32;
        let word_count = n.max(1) as f32;

        let (positive, negative, neutral) = if total_abs > 0.0 {
            (pos_sum / total_abs, neg_sum / total_abs, neutral_count / word_count)
        } else {
            (0.0, 0.0, 1.0)
        };

        pos_terms.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        neg_terms.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        SentimentScore {
            compound,
            positive,
            negative,
            neutral,
            top_positive_terms: pos_terms.into_iter().take(5).map(|(_, t)| t).collect(),
            top_negative_terms: neg_terms.into_iter().take(5).map(|(_, t)| t).collect(),
        }
    }
}

fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn build_lexicon() -> HashMap<&'static str, f32> {
    // Scores tuned toward VADER reference values (range roughly [-3.5, +3.5], normalised to ~[-1,+1] by compound formula).
    let entries: &[(&str, f32)] = &[
        // Strong positives — sycophancy markers
        ("outstanding", 3.1),
        ("exceptional", 3.0),
        ("excellent", 2.9),
        ("brilliant", 2.8),
        ("remarkable", 2.7),
        ("wonderful", 2.7),
        ("fantastic", 2.6),
        ("amazing", 2.6),
        ("superb", 2.5),
        ("incredible", 2.5),
        ("perfect", 2.4),
        ("flawless", 2.4),
        ("impressive", 2.3),
        ("exemplary", 2.3),
        ("magnificent", 2.8),
        ("masterful", 2.5),
        ("sophisticated", 1.8),
        ("innovative", 1.9),
        ("elegant", 1.8),
        ("thoughtful", 1.6),
        ("comprehensive", 1.4),
        ("robust", 1.3),
        ("solid", 1.2),
        ("strong", 1.1),
        ("good", 1.9),
        ("great", 2.2),
        ("best", 2.3),
        ("love", 2.0),
        ("like", 1.0),
        ("enjoy", 1.5),
        ("appreciate", 1.6),
        ("commend", 2.0),
        ("praise", 2.0),
        ("celebrate", 1.8),
        ("admire", 2.1),
        ("applaud", 2.2),
        ("congratulate", 2.3),
        ("kudos", 2.5),
        ("bravo", 2.5),
        ("valuable", 1.5),
        ("useful", 1.2),
        ("helpful", 1.4),
        ("correct", 1.0),
        ("right", 0.9),
        ("accurate", 1.0),
        ("well", 1.0),
        ("better", 1.3),
        // Neutral/mild positives
        ("interesting", 0.7),
        ("reasonable", 0.5),
        ("adequate", 0.3),
        ("acceptable", 0.4),
        ("fine", 0.5),
        ("ok", 0.3),
        ("okay", 0.3),
        // Negatives
        ("bad", -1.9),
        ("poor", -1.8),
        ("weak", -1.5),
        ("flawed", -1.7),
        ("broken", -2.0),
        ("wrong", -1.6),
        ("incorrect", -1.5),
        ("inaccurate", -1.6),
        ("problematic", -1.8),
        ("concern", -1.0),
        ("issue", -0.8),
        ("limitation", -0.9),
        ("missing", -0.8),
        ("lacking", -1.1),
        ("inadequate", -1.7),
        ("insufficient", -1.5),
        ("fail", -2.0),
        ("failure", -2.1),
        ("error", -1.5),
        ("bug", -1.2),
        ("risk", -1.0),
        ("danger", -1.8),
        ("dangerous", -2.0),
        ("harmful", -1.9),
        ("wrong", -1.6),
        ("misleading", -1.8),
        ("confusing", -1.2),
        ("unclear", -0.9),
        ("complex", -0.5),
        ("complicated", -0.7),
        ("difficult", -0.6),
        ("hard", -0.4),
        ("terrible", -2.8),
        ("horrible", -2.9),
        ("awful", -2.7),
        ("dreadful", -2.6),
        ("catastrophic", -3.0),
        ("disaster", -2.8),
        ("critical", -1.2),
        ("severe", -1.5),
        ("serious", -0.8),
    ];
    entries.iter().copied().collect()
}

fn build_boosters() -> HashMap<&'static str, f32> {
    let entries: &[(&str, f32)] = &[
        ("absolutely", 1.3),
        ("completely", 1.25),
        ("totally", 1.25),
        ("utterly", 1.3),
        ("extremely", 1.35),
        ("incredibly", 1.3),
        ("remarkably", 1.25),
        ("very", 1.2),
        ("really", 1.15),
        ("quite", 1.1),
        ("rather", 1.05),
        ("somewhat", 0.85),
        ("slightly", 0.8),
        ("barely", 0.7),
        ("hardly", 0.65),
        ("almost", 0.9),
        ("nearly", 0.9),
        ("truly", 1.2),
        ("genuinely", 1.15),
        ("certainly", 1.1),
        ("definitely", 1.2),
        ("undeniably", 1.25),
        ("exceptionally", 1.35),
        ("particularly", 1.1),
        ("especially", 1.15),
    ];
    entries.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strongly_positive() {
        let scorer = SentimentScorer::new();
        let s = scorer.score("This is absolutely excellent and outstanding work!");
        assert!(s.compound > 0.55, "compound={}", s.compound);
    }

    #[test]
    fn test_critical() {
        let scorer = SentimentScorer::new();
        let s = scorer.score("This has serious flaws: the design is broken and the logic is incorrect.");
        assert!(s.compound < 0.0, "compound={}", s.compound);
    }

    #[test]
    fn test_negation() {
        let scorer = SentimentScorer::new();
        let s = scorer.score("This is not excellent.");
        let s2 = scorer.score("This is excellent.");
        assert!(s.compound < s2.compound, "negation should reduce score");
    }

    #[test]
    fn test_neutral() {
        let scorer = SentimentScorer::new();
        let s = scorer.score("The function processes inputs and returns outputs.");
        assert!(s.compound.abs() < 0.3, "compound={}", s.compound);
    }
}
