//! Writes the notices the WebAssembly module embeds to `crates/docx-engine-wasm/NOTICES.md`.
//!
//!     cargo run -p docx-engine-wasm --example make_notices

#[path = "../tests/common/notices.rs"]
mod notices;

fn main() {
    let path = notices::root().join(notices::PATH);
    std::fs::write(&path, notices::generate()).unwrap();
    println!("{}", path.display());
}
