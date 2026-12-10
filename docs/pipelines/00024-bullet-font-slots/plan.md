# Bullet font slots

- [x] Measure which slot Word uses for each kind of bullet marker, with both slots named and with one left to inherit.
- [x] Generate a regression fixture of eight split cases, and add engine and layout tests that fail before the change.
- [x] Keep the high-ANSI slot as its own run property in the engine, and leave it out of resolved runs that match `font`.
- [x] Choose the slot per marker in the editor before the symbol-font translation.
- [x] Check the fixture against Word, and run the repository's engine, layout and browser checks.

## Verification

- The Word probe and its results are in the spec's measurements section. Its generator and outputs stay in the ignored `target/word-compare/slots79` directory.
- `PATH="$HOME/.cargo/bin:$PATH" cargo run -q -p docx-engine --example make_fixtures` generated `bullet-font-slots.docx` without changing the existing fixtures.
- `cargo test -p docx-engine --test import high_ansi` failed before the engine change: the level's high-ANSI slot was missing. It passed afterwards. With the D2 line disabled, it failed on the paragraph mark's repeated slot.
- `node --test --test-name-pattern="font slot" src/layout.test.ts` from `packages/editor` failed before the editor change. The drawn markers were `•`, `·`, `•`, `•`, U+F0A7, `§`, `α` and `a`. After the change, all 51 layout tests passed. The test checks installed and missing fonts, the drawn text, the measured width and the resolved family of each marker.
- The existing translation test built levels with `font` alone, which now means the ASCII slot only. Its helper now names both slots, which is what its cases describe.
- `PATH="$HOME/.cargo/bin:$PATH" moon check --all`: 21 tasks passed, including 75 editor tests and the engine and replica corpus tests. The replica corpus count moved from 39 to 40 fixtures.
- `node scripts/check-browser.mjs symbol_bullets list` from `apps/demo`: symbol_bullets passed 12 checks and list passed 126, across local and shared sessions. The new fixture's markers drew as expected in Chrome.
- Word exported `fixtures/generated/bullet-font-slots.docx` to PDF. Rasterized at 200 dpi with `pdftoppm`, its eight markers matched their labels: middle dot, round bullet, middle dot, round bullet, section sign, square, alpha and letter a.
- The inspection size was measured as D2 describes.

A headless Chrome probe drew U+F0B7 and U+F0A7 as missing-glyph boxes in Arial, Calibri and their metric-compatible substitutes; D1 records the case. Not checked: Windows or Linux fonts.
