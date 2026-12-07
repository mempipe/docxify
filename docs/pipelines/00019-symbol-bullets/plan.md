# Symbol-font bullets

- [x] Generate a five-level fixture from the issue. Export it in Word and inspect the rendered page.
- [x] Add layout regression tests for installed and missing symbol fonts, fallback, and unchanged stored values. See them fail before changing the renderer.
- [x] Translate the marker in the paragraph layout, before measuring or painting.
- [x] Build the demo, check the fixture in Chrome against Word, and run the repository's checks.

## Verification

- `cargo run -q -p docx-engine --example make_fixtures` generated the new fixture without changing the existing files.
- Word PDF export succeeded, and `pdftoppm` rendered the five markers. The shapes are recorded in D1.
- `node --test --test-name-pattern='symbol-font' src/layout.test.ts` from `packages/editor` failed on both regression checks before the layout change and passed afterwards.
- `PATH="$HOME/.cargo/bin:$PATH" moon check --all`: passed, 21 tasks, 73 editor tests. The new fixture also passes the engine and replica corpus tests. The first run found the replica corpus count still expected 37 fixtures; it now expects 38.
- `node apps/demo/scripts/check-browser.mjs symbol_bullets list`: passed, 4 symbol-marker checks and 126 list-editing checks across local and collaborative sessions.
- Chrome's actual painted markers visually match the five shapes in Word's rendered PDF (local comparison crops in `target/word-compare/symbol-bullets-{word,chrome}.png`). The text-only score is unsuitable here because Word's PDF exposes legacy codes instead of several visible glyphs.
- Missing Wingdings is covered by a resolver with no installed fonts in the layout test. Linux and mobile browser glyph appearance was not measured.

The build used rustup's Rust 1.100.0, which has the WebAssembly target installed. Homebrew's Rust of the same version was first on PATH and lacks that target.
