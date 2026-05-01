use super::super::ControlTokenSanitizer;

#[test]
fn strips_split_channel_thought_and_keeps_final_text() {
    let mut sanitizer = ControlTokenSanitizer::default();

    assert_eq!(sanitizer.push("<|chan"), "");
    assert_eq!(sanitizer.push("nel>_thought private notes "), "");
    assert_eq!(sanitizer.push("<|channel>final Answer"), "Answer");
    assert_eq!(sanitizer.push(" text"), " text");
    assert_eq!(sanitizer.finish(), "");
}

#[test]
fn strips_harmony_markers_and_suppresses_analysis() {
    let mut sanitizer = ControlTokenSanitizer::default();

    let clean = sanitizer.push(
        "<|channel|>analysis<|message|>hidden<|end|><|start|>assistant<|channel|>final<|message|>Visible",
    );

    assert_eq!(clean, "Visible");
    assert_eq!(sanitizer.finish(), "");
}

#[test]
fn strips_gemma_turn_markers() {
    let mut sanitizer = ControlTokenSanitizer::default();

    assert_eq!(
        sanitizer.push("<start_of_turn>model\nHello<end_of_turn>"),
        "Hello"
    );
    assert_eq!(sanitizer.finish(), "");
}

#[test]
fn strips_gemma4_turn_markers() {
    let mut sanitizer = ControlTokenSanitizer::default();

    assert_eq!(sanitizer.push("<|turn>model\nHello<turn|>"), "Hello");
    assert_eq!(sanitizer.finish(), "");
}

#[test]
fn finish_drops_incomplete_control_marker() {
    let mut sanitizer = ControlTokenSanitizer::default();

    assert_eq!(sanitizer.push("Visible <|chan"), "Visible ");
    assert_eq!(sanitizer.finish(), "");
}
