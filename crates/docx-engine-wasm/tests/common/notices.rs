//! The third-party notices of the WebAssembly module and the editor package
//! that ships it: the data tables they embed, and the crates linked into the
//! module.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// Where the generated notices are checked in, from the repository's root.
pub const PATH: &str = "crates/docx-engine-wasm/NOTICES.md";

/// Each third-party table compiled into a distribution, and the notice beside it.
const EMBEDDED: [(&str, &str); 1] = [(
    "packages/editor/src/symbols.ts",
    "packages/editor/src/symbols-NOTICE.md",
)];

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn generate() -> String {
    let root = root();
    let mut out = String::from(
        "# Third-party notices\n\nThe docxify WebAssembly module and the `@mempipe/docxify-editor` package are built from the following third-party work, each with the notice its license asks to go with every copy. The crates are listed for every platform their dependencies support, so the list can name a crate that a browser build leaves out. Each is licensed under its own terms, given here. The Mempipe Source License in `LICENSE.md` does not apply to it.\n",
    );
    for (file, notice) in EMBEDDED {
        out += &format!("\n## {file}\n\n{}", read(&root.join(notice)));
    }
    out += &format!(
        "\n## Rust standard library {}\n\nLicense: MIT OR Apache-2.0, and Unicode-3.0 for the Unicode tables in `core`\n\nThe module links `core`, `alloc` and `std` from this Rust release.\n\n{}\n{}",
        toolchain(),
        read(&root.join("crates/docx-engine-wasm/notices/rust.txt")),
        read(&root.join("crates/docx-engine-wasm/notices/rust-unicode.txt"))
    );
    for package in linked() {
        let name = package["name"].as_str().unwrap();
        let version = package["version"].as_str().unwrap();
        let license = package["license"].as_str().unwrap_or("not stated");
        out += &format!("\n## {name} {version}\n\nLicense: {license}\n");
        let manifest = Path::new(package["manifest_path"].as_str().unwrap());
        for text in texts(name, license, manifest.parent().unwrap()) {
            out += &format!("\n{text}");
        }
    }
    out
}

/// The third-party packages linked into the module on any platform, by name
/// and version. A proc macro runs at compile time and is not linked, so
/// neither it nor what only it depends on is listed.
fn linked() -> Vec<Value> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Value = serde_json::from_slice(&output.stdout).unwrap();
    let packages = metadata["packages"].as_array().unwrap();
    let package = |id: &str| packages.iter().find(|p| p["id"] == id).unwrap();
    let nodes = metadata["resolve"]["nodes"].as_array().unwrap();
    let workspace = metadata["workspace_members"].as_array().unwrap();
    let proc_macro = |id: &str| {
        let targets = package(id)["targets"].as_array().unwrap();
        targets.iter().any(|t| t["kind"][0] == "proc-macro")
    };

    let module = workspace
        .iter()
        .map(|id| id.as_str().unwrap())
        .find(|id| package(id)["name"] == "docx-engine-wasm")
        .unwrap();
    let mut seen = vec![module];
    let mut queue = seen.clone();
    while let Some(id) = queue.pop() {
        let node = nodes.iter().find(|n| n["id"] == id).unwrap();
        for dep in node["deps"].as_array().unwrap() {
            let normal = dep["dep_kinds"].as_array().unwrap();
            let id = dep["pkg"].as_str().unwrap();
            if normal.iter().any(|k| k["kind"].is_null()) && !seen.contains(&id) && !proc_macro(id)
            {
                seen.push(id);
                queue.push(id);
            }
        }
    }
    let mut linked: Vec<Value> = seen
        .into_iter()
        .filter(|id| !workspace.iter().any(|w| w == id))
        .map(|id| package(id).clone())
        .collect();
    linked.sort_by_key(|p| (p["name"].to_string(), p["version"].to_string()));
    linked
}

/// The license texts a package's notice carries: its license files, or the
/// text kept in `notices/` for a package that ships none. Where the license
/// is a choice, the Apache-2.0, CC0-1.0 and Unlicense texts are left out, so
/// the notice carries the remaining choice, such as MIT or MIT-0.
fn texts(name: &str, license: &str, dir: &Path) -> Vec<String> {
    let choice = license.contains(" OR ");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let file = path.file_name().unwrap().to_string_lossy().to_lowercase();
            let licensing = ["licence", "license", "copying", "notice", "unlicense"]
                .iter()
                .any(|stem| file.starts_with(stem));
            let other = ["apache", "unlicense", "cc0"]
                .iter()
                .any(|other| file.contains(other));
            licensing && !(choice && other)
        })
        .collect();
    files.sort();
    if files.is_empty() {
        let kept = root().join(format!("crates/docx-engine-wasm/notices/{name}.txt"));
        assert!(
            kept.exists(),
            "{name} ships no license file: keep its license text in {}",
            kept.display()
        );
        files.push(kept);
    }
    files.iter().map(|path| read(path)).collect()
}

/// The Rust release `rust-toolchain.toml` pins, whose standard library the
/// module links.
fn toolchain() -> String {
    let file = read(&root().join("rust-toolchain.toml"));
    let line = file
        .lines()
        .find(|l| l.trim_start().starts_with("channel"))
        .unwrap();
    line.split(['"', '\'']).nth(1).unwrap().to_string()
}

fn read(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let text = text.trim_end();
    format!("{text}\n")
}
