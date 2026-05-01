fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

pub fn ids_fuzzy_match(a: &str, b: &str) -> bool {
    let a = norm(a);
    let b = norm(b);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a == b {
        return true;
    }
    a.contains(&b) || b.contains(&a)
}

pub fn is_embedding_model_id(model_id: &str, configured_embedding_model: &str) -> bool {
    ids_fuzzy_match(model_id, configured_embedding_model)
}
