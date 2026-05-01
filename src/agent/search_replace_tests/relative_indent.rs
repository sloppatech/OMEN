use super::*;

#[test]
fn relative_indent_round_trip() {
    let o = "    Foo\n        Bar\n    Baz\n";
    let mut ri = RelativeIndenter::new(&[o]).unwrap();
    let rel = ri.make_relative(o).unwrap();
    let abs = ri.make_absolute(&rel).unwrap();
    assert_eq!(abs, o);
}
