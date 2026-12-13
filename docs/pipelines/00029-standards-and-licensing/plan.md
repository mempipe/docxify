# Standards alignment and third-party notices: plan

## Steps

1. **Notices in the module and the package** (D2, D3). Generator, kept texts, `notices()`, `engine.notices()`, `NOTICES.md` in the package, `deny.toml` and the `licenses` task. Done.
2. **Notices in the demo** (D3, D4). `NOTICES.txt` from the build metadata with the npm allow list, the panel link and the `notices` browser check. Done.
3. **Docs by the standard** (D1). `docs/parity.md` became `docs/features.md`, with docxify's own column. The READMEs and the package description describe docxify without comparisons. The update-fields menu item and its doc comments name `w:updateFields` and cite §17.15.1.90. Done.
4. **Divergences** (D6). Earlier decisions read against the clauses, and the main quotes checked in the Part 1 and Part 4 texts. Done. Follow-up pipelines are recommended, not opened.
5. **Verification and review.** The checks below, then independent review.

## Verified

| What | Command | Result |
| --- | --- | --- |
| The checked-in notices are what the generator writes | `cargo test -p docx-engine-wasm --test notices` | 1 passed; failed before the Rust standard library section was regenerated |
| The stale-notice test fails on drift | edited `NOTICES.md` by hand, ran the test | failed, as expected |
| Linked crates' licenses are allowed | `cargo deny check licenses` | `licenses ok` |
| cargo-deny fails on a license outside the list | removed `Zlib` from `deny.toml` | failed on `zlib-rs`, as expected |
| `engine.notices()` matches the packed `NOTICES.md` | `pnpm --dir packages/editor run test` | failed before `notices` existed, passes after |
| The demo build fails on a license outside its list | removed `ISC` from the list | `lucide-react 1.76.0 is licensed ISC, which is not in the allowed list` |
| The demo panel links the notices, the server sends them as text, and the file covers the project's license, the module, bundled packages, served fonts and samples | `node scripts/check-browser.mjs notices`, in `apps/demo` | 5 checks passed. With the link removed, the file checks failed. Without the server's `.txt` type, the content-type check failed on `application/octet-stream`. |
| Every project's checks, with the new `licenses` task | `moon check --all` | 23 tasks passed, again after the review fixes |
| The demo in a browser | `moon run demo:browser` | 32 features, 0 failed, again after the review fixes |
| The packed package carries the notices | `pnpm pack`, then read the tarball | 55 files. `NOTICES.md` is byte-identical to the generated file. The module embeds it. `dist/symbols.js` keeps the Unicode notice. |
| The built demo serves its notices | read `apps/demo/web/dist` | `NOTICES.txt` is written. The bundle has the link. |
| A host's engine adapter without `notices` still type-checks | `tsc --noEmit` on a scratch adapter passed to `alone()` | `TS2345` before `LoadedDocxEngine`; passes after |
| The publish script's checks include the module's notices and licenses | `moon run editor:test editor:types docx-engine-wasm:test docx-engine-wasm:licenses` | 8 tasks passed |
