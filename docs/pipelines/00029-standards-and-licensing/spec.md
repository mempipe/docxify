# Standards alignment and third-party notices: decisions

The [intent](intent.md) states the outcome. The sibling project deckify took the same decisions in [mempipe/deckify#22](https://github.com/mempipe/deckify/pull/22): its pipeline 00011 D8 and D9, and its pipeline 00010.

## Set by the operator

These are not the builder's to change.

- 2026-12-13, direction: ECMA-376 / ISO/IEC 29500 is the primary specification, and Word is an interoperability test. Notices travel with every distribution.
- 2026-12-13, wording: describe docxify by the standard first, then its interoperability with Word. "mentioning word for interoperability is ok, but focus is on standard ecma. do not mention parent company".
- 2026-12-13, the layout comparison script `apps/demo/scripts/compare-with-word.mjs` stays as it is.
- 2026-12-13, approval: every decision in this spec is approved.
- 2026-12-13, differences: "we try to follow spec, and if spec differ, we decide if we prefer interop with word or not." Each such choice is a compatibility exception under D1.
- 2026-12-13, the release that carries the notices (D5) comes later.
- 2026-12-13, the Rust standard library's own crates.io dependencies stay out of the notices for now.
- 2026-12-13, the update-fields menu item reads "Mark fields to update on open".
- 2026-12-13, the Symbol bytes that `symbol.txt` maps to private use cite the Unicode Character Database for their characters. Each takes the character named for its glyph, with values unchanged.

## The standard

### D1 — ECMA-376 is the specification docxify follows

Binding: later pipelines that decide how docxify reads, lays out or writes DOCX.

Overturns: 00004 D1, only its bullets that make Word the measure and the source of what the engine resolves. Its other bullets stand.

The reference is [ECMA-376](https://ecma-international.org/publications-and-standards/standards/ecma-376/), in these editions:

| Part | Covers | Edition |
| --- | --- | --- |
| 1 | Fundamentals and markup language reference: WordprocessingML, DrawingML, shared types | 5th, December 2016 |
| 2 | Open Packaging Conventions | 5th, December 2021 |
| 3 | Markup Compatibility and Extensibility | 5th, December 2015 |
| 4 | Transitional migration features | 5th, December 2016 |

A later pipeline violates this decision if it settles a format rule from an application's result alone.

- **Cite the clause.** When a rule matters, cite it as "ECMA-376 Part 1, §17.15.1.90". The parts have separate editions, so name the edition when it is not the one above.
- **Record a compatibility exception separately.** Some clauses leave behavior to implementations, such as §17.15.3.4 `compatSetting`. Sometimes interoperability needs a reading the clause does not state. Either way, the deciding spec records the exception: the clause, what it says, what docxify does, the evidence (a fixture and the check that covers it), and the reason.
- **Test interoperability with Word.** Word is a test of whether a file works, not the authority on what it means.
- **Claim only what is checked.** The docs do not claim full conformance. A feature is described by the clauses it implements and the checks that cover it.

Decisions already taken by observing Word still describe the engine. They stand as compatibility choices until a pipeline revisits them. D6 lists the ones that need it.

What would overturn this: an operator decision to adopt a different primary specification.

## Notices

### D2 — The module and the package carry the notices of what they include

The WebAssembly module links Rust crates under permissive licenses that ask for their notice to go with every copy. The editor package embeds Unicode mapping data in `symbols.ts`. So:

- **One generated file.** `crates/docx-engine-wasm/NOTICES.md` is written from `cargo metadata` by `cargo run -p docx-engine-wasm --example make_notices`. It follows the module's normal dependencies on any platform, without proc macros, which run at compile time and are not linked. It is deckify's 00010 D2 method.
- **Every platform, not only the browser's.** Filtering to `wasm32-unknown-unknown` would drop about ten crates, `r-efi` among them, and its kept text. The list stays on every platform, as deckify's notices do, so both projects generate notices the same way and the generator needs no build flags. Listing a crate the build leaves out costs nothing, and the header says the list can. The cost is keeping `r-efi`'s text current.
- **Each crate's own text.** A crate's license files are copied as they are. Where a crate offers a choice of licenses, the Apache-2.0, CC0-1.0 and Unlicense texts are left out, and the notice carries the remaining choice, MIT or MIT-0. A crate that ships no license file has its upstream text kept in `crates/docx-engine-wasm/notices/`, from the commit its published version records.
- **The Rust standard library.** The module links `core`, `alloc` and `std`, which `cargo metadata` does not list. The notice adds Rust's MIT text and the Unicode License v3 that Rust applies to `core`'s Unicode tables, kept in `notices/`, under the release `rust-toolchain.toml` pins, so a toolchain change makes the file stale. The standard library's own crates.io dependencies, which Rust lists in the toolchain's `COPYRIGHT-library.html`, are not listed, as the operator accepted.
- **Data tables beside the code.** `packages/editor/src/symbols-NOTICE.md` names the sources of the symbol tables and carries the Unicode notice. The generator includes it.
- **Inside the module.** `notices()` returns the file from the module, so a host that moves or renames the module still has them. The engine `loadDocxEngine` gives exposes it as `notices()`, on a `LoadedDocxEngine` type that extends `DocxEngine`. `DocxEngine` itself is unchanged, so a host's own engine adapter still type-checks.
- **In the package.** The editor's build copies the file to `NOTICES.md`, and `package.json` `files` lists it.

The package's own npm dependencies install as separate packages, each with its own license. A host that bundles them includes their notices, as the editor's README says.

Rejected: a hand-kept list. It goes stale on the first dependency update.

### D3 — Checks fail on a disallowed license or a stale notice

- **Rust.** `moon run docx-engine-wasm:licenses` runs `cargo deny check licenses` against the allow list in `deny.toml`: Apache-2.0, CC0-1.0, MIT, MIT-0, Unicode-3.0, Unlicense and Zlib. Development dependencies are left out, since they are not shipped.
- **Stale notices.** A test in `crates/docx-engine-wasm/tests/notices.rs` fails when `NOTICES.md` differs from what the generator writes. `packages/editor/src/session.test.ts` checks that `engine.notices()` matches the packed file.
- **Before publishing.** `packages/editor/publish.sh` runs both Rust checks with the package's own, since the package's test alone compares two copies of the same file.
- **npm.** The demo's build fails on a bundled or served package that has no license file, or whose license is outside its allow list: 0BSD, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, MIT and OFL-1.1.

Adding a license to either list is a decision. A copyleft license would change what the distribution's license can be.

### D4 — The demo links its notices

The demo's build writes `web/dist/NOTICES.txt`, in this order:

1. the project's `LICENSE.md`;
2. the module's third-party notices, read through `engine.notices()`;
3. under its own heading, the license files of every package esbuild bundled, found from its metafile, the Fontsource packages the editor loads fonts from at run time, and the licenses of the real-world sample documents.

"Licenses and notices", at the foot of the panel, links to the file. The demo's server sends it as text, so the browser shows it rather than saving it. `node scripts/check-browser.mjs notices` checks the link, the content type and the file.

## The published package

### D5 — Published versions without notices are fixed by the next release

The published versions 0.1.0 to 0.2.1 of `@mempipe/docxify-editor` include the module without its third-party notices. 0.1.1 and later keep the Unicode notice inside `dist/symbols.js`.

Recommended, after the operator approves a release:

1. Publish the next version, which carries `NOTICES.md` and `engine.notices()`.
2. Deprecate 0.1.0 to 0.2.1 with `npm deprecate`, pointing to that version.

This pipeline publishes nothing.

## Gaps against the standard

### D6 — Divergences go to their own pipelines

The earlier decisions that interpret markup were read against ECMA-376 5th edition. Clauses are in Part 1 unless named otherwise. Behavior is unchanged here. Each item below needs its own pipeline, which either follows the clause or records a compatibility exception under D1.

**Gaps, where docxify does not yet do what the clause says:**

| Decision | docxify | Clause |
| --- | --- | --- |
| 00004 D1 | Bold, italic, caps, strike and hidden override across style levels | §17.7.3: toggle properties combine "by a Boolean XOR" |
| 00025 D1 | Several default styles: the first by style ID is used, for tables, paragraphs and characters | §17.7.4.17: "the last instance of a style with this property shall be used" |
| 00006 limits | Editing a `w:temporary` control keeps the control | §17.5.2.43: the control "shall be removed" when its contents are modified |
| 00009 deferred | `w14:paraId` is written without `w14` in `mc:Ignorable` | Part 3 §7.2, and Part 4 §2.1: a part is valid against the schema after extensions are removed |
| 00026 D1 | A width such as `10pt` is not read | §17.18.107 `ST_MeasurementOrPercent` includes universal measures |
| 00015 D1 | `w:hideMark` is not read for row height | §17.4.21 |
| 00008 D5, 00025, 00026 | A style's table, row and cell properties other than margins and indent, the default table style's other properties, and `tblPrEx` margins are not applied | §17.7.6, §17.7.4.17, §17.4.41 |

**Compatibility choices, where earlier decisions followed observed behavior that the clause states differently.** Each needs a compatibility exception recorded with its existing evidence, or a change:

| Decision | docxify | Clause |
| --- | --- | --- |
| 00008 D1 | No `w:tblLook` turns on the header row and first column | §17.4.55: the default applies banding, "but not the first row, last row, first column, or last column" |
| 00008 D2 | Row bands before column bands, and first and last column before first and last row | §17.7.6 lists column bands before row bands, and rows before columns |
| 00008 D4 | Border weight from the width and a renumbered style list | §17.4.66: the line count times the border number |
| 00014 D6, D7 | At least: extra room above the text. Exactly: baseline at four fifths of the line | §17.3.1.33: text "shall be centered" when the line is too tall, and at the bottom when too short |
| 00025 D1 | No margins in the style hierarchy gives 0 left and right | §17.4.34, §17.4.11: 115 twentieths of a point by default |
| 00025 D1, 00027 D5 | "Normal Table" is recognized by name, with fixed margins and indent | §17.4.62: the style's own properties apply |
| 00025 D1 | A reference to a missing table style takes the default table style | §17.4.62: "no table style shall be applied" |
| 00026 D1 | `nil` with `w:w` on a cell inherits. `pct` and `auto` on a table give 0 | §17.18.90 `nil`; §17.4.34: `pct` and `auto` "shall be ignored" |
| 00024 D1 | A level naming only an `hAnsi` font draws ASCII markers in it | §17.3.2.26 |
| 00028 D2 | Content nested more than 100 levels is refused | Part 1 §2.2: a conforming consumer "shall not reject" a conforming document |

**Open readings, where the clause does not settle the behavior:**

- 00008 D1: whether `w:tblLook` gates the corner formats.
- 00008 D4: which end of the precedence list wins a tie.
- 00012, 00027: whether a compound border's `sz` is per line or the whole border.
- 00014 D2: what "single line height" means for a line that holds a picture.
- 00027 D5: whether the table's "leading edge" in §17.4.50 is its border.
- 00006 D4: what an empty control shows without `w:placeholder` (§17.5.2.25).

Not checked: Part 2 against 00001's package rules, §17.4.84 `vMerge`, and the layout code behind 00014, 00015 and 00027, which was taken from their specs.

Tracked in issue #98. Recommended order: the four small gaps first (toggle properties, the last default style, `w:temporary` and `mc:Ignorable`), then the table-style choices as one pipeline, since they share fixtures and checks.

## What stays

- **Source comments that name Word** as an interoperability note stay, as the operator allowed. Doc comments that a host reads now cite the clause first, where this work touched them.
- **Historical intents and records** stay as written, including those that measured docxify against Word.
