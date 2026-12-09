# Legacy symbol-font bullet markers

- [x] Measure Word's rendering of byte-valued and Unicode markers in Symbol and Wingdings.
- [x] Generate a regression fixture covering the confirmed cases and add layout tests that fail before the fix.
- [x] Extend the existing bullet-marker translation at the shared measurement and painting boundary.
- [x] Check the fixture against Word and run the repository's engine, layout and browser checks.

## Verification

- The paired byte probes and representative Word renders are described in D1. The full probe inputs covered U+0020–U+00FF and U+F020–U+F0FF, one marker per list definition and one paragraph per code, using the original fixture's paragraph formatting and hanging indent.
- `PATH="$HOME/.cargo/bin:$PATH" cargo run -q -p docx-engine --example make_fixtures` generated `legacy-symbol-bullets.docx` without changing the existing fixtures. The replica corpus now contains 39 fixtures.
- `node --test --test-name-pattern='symbol-font' src/layout.test.ts` from `packages/editor`: both new legacy-marker regression checks failed before the rendering change. The blank-space and unassigned-byte assertions also failed before their respective fixes. All three symbol-font tests passed afterwards. The tests check installed and absent font resolution, the line breaker's measured text, unchanged stored values and fonts, and the existing private-use rules.
- `PATH="$HOME/.cargo/bin:$PATH" moon check --all`: 21 tasks passed, including 74 editor tests and the engine and replica corpus tests.
- `node apps/demo/scripts/check-browser.mjs symbol_bullets list`: 134 checks passed across local and collaborative sessions, including 8 checks for the two symbol-font fixtures.
- Word 16.115.3 for Mac exported `fixtures/generated/legacy-symbol-bullets.docx` to a one-page PDF. It was rasterized at 150 dpi using `pdftoppm`. Chrome's rendered page matches the intended 15 marker shapes, including the Windows logo with installed Wingdings and the blank space markers. As in 00019, the exact Symbol metrics differ, and genuine Unicode glyphs may use different fallback faces. The text-only comparison is unsuitable because the PDF exposes legacy character values and extracts some markers on separate lines from their paragraph text. `node apps/demo/scripts/compare-with-word.mjs generated/legacy-symbol-bullets.docx` returned exit 1: both renders contain one page, but only 4 of 21 scored lines matched. The default all-fixture comparison therefore also reports this fixture outside tolerance even though the shapes match.
- A separate Chrome probe reopened the fixture with Wingdings availability forced false by substituting the generic font for Wingdings in the canvas font-availability probe only. It showed the square, check, smiley and round bullet with the fallback font, and a plain bullet instead of the unavailable Windows logo. The two blank markers remained blank. No browser exceptions occurred.
- Windows and Linux font rendering were not measured. Unknown legacy glyphs without a Unicode equivalent deliberately use the plain-bullet fallback under D1.

The Word and Chrome captures are in the local ignored `target/word-compare` directory: `generated--legacy-symbol-bullets-word-1.png`, `legacy-symbol-bullets-chrome.png` and `legacy-symbol-bullets-missing-chrome.png`.
