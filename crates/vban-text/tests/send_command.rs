#[test]
fn fixture_text_command_decodes() {
    let path = format!(
        "{}/../../tests/fixtures/text_command.bin",
        env!("CARGO_MANIFEST_DIR")
    );
    let data = std::fs::read(&path).unwrap();
    let payload = &data[28..];
    let cmd = std::str::from_utf8(payload).expect("valid UTF-8");
    assert!(cmd.contains("Strip[0].Mute=1"));
    assert!(cmd.contains("Strip[0].Gain=-6.0"));
}
