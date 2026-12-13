#[path = "common/notices.rs"]
mod notices;

#[test]
fn the_checked_in_notices_are_what_the_generator_writes() {
    let checked_in = std::fs::read_to_string(notices::root().join(notices::PATH)).unwrap();
    assert!(
        checked_in == notices::generate(),
        "{} is stale: run `cargo run -p docx-engine-wasm --example make_notices`",
        notices::PATH
    );
}

#[test]
fn the_module_gives_its_notices() {
    let text = docx_engine_wasm::notices();
    assert!(text.starts_with("# Third-party notices\n"));
    assert!(text.contains("\n## roxmltree "));
    assert!(text.contains("The Mempipe Source License"));
}
