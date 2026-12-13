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
