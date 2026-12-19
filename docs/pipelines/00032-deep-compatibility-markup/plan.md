# Deep compatibility markup

- [x] Reproduce the abort when opening, in a release test on a 2 MiB thread.
- [x] Walk compatibility branches with a heap stack (D1).
- [x] Look for other walks over markup that adds no nodes. A scan for functions that take XML nodes and call themselves, alone or in a cycle, found `format::stripped`. The importer's cycle adds a node for each level, so the #95 limit bounds it.
- [x] Reproduce the abort when filling such a control, and strip properties with a heap stack and one output (D2).
- [x] Check the WebAssembly build in Node and the demo in Chrome.

## Verification

- `cargo test --release -p docx-engine --test deep_markup`: both tests pass. They run in their own test binary, so an abort does not hide the results of other tests. With `controls.rs` as on `main`, the opening test aborted the binary with a stack overflow. With `format.rs` as on `main`, the filling test did.
- The opening test opens, inspects and exports a control whose properties nest 100,000 compatibility blocks, and opens it in the editor. It checks that the lock at the innermost level is read, then opens an ordinary document in the same process.
- The filling test fills a control whose properties nest 100,000 compatibility blocks, and checks that the export keeps them and drops the placeholder flag.
- `format::tests::removal_reaches_into_nested_compatibility_markup_and_keeps_the_rest` checks the exact output of `without` when it removes elements inside nested compatibility markup, next to a comment and a processing instruction. It passes with the old `stripped`, and fails when an emptied element is cut at the wrong point.
- `cargo test --release -p docx-engine`: every test passes, including the #95 tests in `import.rs` and the compatibility branch tests in `codec/controls.rs`.
- `moon check --all`: 23 tasks passed.
- The old and new `stripped` gave equal output on every element of every fixture part (D2).
- The WebAssembly module in Node 26.13.1, at 1,000, 3,000, 10,000, 30,000 and 100,000 levels: the open document read its lock, the filled control exported its text, and an ordinary document opened afterwards. On `main`, 3,000 levels and more threw `RangeError: Maximum call stack size exceeded` without trapping.
- The built demo in headless Chrome 159.0.8154.59, opened through its file picker: both documents at 100,000 levels were drawn, the control was filled through the page's replica, and another document opened afterwards, with no exceptions. On `main`, the demo said it could not open the control with a placeholder. It neither drew nor refused the locked control within 400 s. It kept the open document, and opened another afterwards.

The Node and Chrome checks were scratch scripts, not committed. Not verified: Safari and Firefox.
