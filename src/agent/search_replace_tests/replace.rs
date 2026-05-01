use super::*;

#[test]
fn exact_replace_works() {
    let original = "a\nb\nc\n";
    let search = "b\n";
    let replace = "B\n";
    let out = flexible_search_replace(original, search, replace, true, 0.9)
        .unwrap()
        .unwrap();
    assert_eq!(out, "a\nB\nc\n");
}
