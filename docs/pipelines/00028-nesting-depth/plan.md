# Nesting depth

- [x] Reproduce the abort for each kind of nesting and each operation, in release, debug and WebAssembly.
- [x] Write tests for the limit and for nesting far past it, and see them fail.
- [x] Refuse content nested past the limit while importing.
- [x] Record the decisions and the parity row, and run all checks.
- [x] Measure how deep Word lets tables nest, as the operator asked on 2026-12-13.

## Verification

- `cargo test -p docx-engine --test import content_nested`: both tests pass. Against the code before the change, the limit test failed its assertion and the far-past test aborted the test process with a stack overflow.
- `moon check --all`: 21 tasks passed.
- `the_deepest_allowed_content_is_edited_and_exported_on_a_small_stack` opens 32 nested tables in the editor, inspects and exports them on a 1 MiB thread. It passes, and it aborts with a 256 KiB stack, so it fails if a walk eats the margin.
- The probe in D2 at 20,000 levels, for every kind and operation, in release and debug: each was refused or opened, and nothing aborted.
- The WebAssembly module in Node 26.13.1: 33 nested tables, 200, 1,000, 3,000 block controls and 5,000 inline controls each returned an `Error`. 32 nested tables opened, drew and inspected.
- `cargo run --release -p docx-engine --example bench 50000`: opening took 166 to 178 ms on `main` and 170 to 177 ms on the branch, three runs each.
- Word 16.115.3 for Mac, through AppleScript: it opened 10 to 1,000 nested tables, each to its full depth (D2).
- Two independent review rounds drew 32 nested tables in the editor demo in Chrome on macOS, and saw deeper files refused with the open document still usable. The last run recorded Chrome 158.0.8127.109.

Not verified: how deep Word lets content controls and links nest. Safari and Firefox were not tried, and a browser's stack was not measured.
