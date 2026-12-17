# Deep compatibility markup decisions

Measurements are from `main` at `d9ae206` and this branch, built with Rust 1.100.0 on macOS (Apple silicon), on 2026-12-18.

### D1 — Walk compatibility markup with a heap stack, instead of limiting its depth

Proposed: awaiting operator approval.

Content controls read their type, binding and lock from every compatibility branch, `mc:Choice` and `mc:Fallback`, in any `mc:AlternateContent` around or inside `w:sdtPr`. The walk that finds them, `possible_children` in `controls.rs`, called itself once for each nested `mc:AlternateContent`. It now keeps the elements still to visit on a heap stack, in the same order, so it reads the same branches and merges the locks in the same order.

The alternative was a second depth limit, on compatibility markup, refused as the #95 limit is. That limit counts document nodes, and compatibility blocks add none, so it cannot see them. A second limit would need its own threshold, its own refusal message and its own tests, and it would refuse files the engine can read. The walk is one function, and the heap it uses grows with markup that `roxmltree` has already parsed into memory.

This does not overturn 00028 D1. That decision chose refusing over explicit stacks for the walks over document nodes, which every layer repeats. This walk is over XML that never becomes nodes. Only the engine reads that XML: the editor and the replica see the nodes it produces.

Before the change, on a 2 MiB thread in release, a control whose properties nest 100,000 compatibility blocks aborted `Document::open`. The WebAssembly build behaved differently:

- In Node 26.13.1 it threw `RangeError: Maximum call stack size exceeded` from 3,000 levels. It did not trap, and it opened another document afterwards.
- In the demo in Chrome 159, the control with a placeholder said it could not open the file. The locked control was neither drawn nor refused within 400 s. Another document opened afterwards in both cases.

What would overturn this: a walk over compatibility markup that needs more than a visit in document order, such as one that must know which branch a property came from.

### D2 — Edits that rewrite properties walk them with a heap stack too

Proposed: awaiting operator approval.

The issue names opening. Once the document opened, the first edit that rewrote the same properties aborted the process instead. `format::without` removes some elements from a properties element, at any depth, and its helper `stripped` called itself once per level of nesting. These edits use it:

- Filling a content control, or typing in one, clears its placeholder flag from `w:sdtPr`.
- Splitting or inserting a paragraph copies `w:pPr` without tracked changes.
- Inserting a row or column copies `w:trPr` and `w:tcPr`.

The issue's outcome is a process that stays usable, so this is the same failure from the same input. The fix is the same: `stripped` now keeps its open elements on a heap stack.

It also writes into one output string. Each level used to copy its child's whole result into its own, so time grew with the square of the depth. Made iterative without that change, filling a control nested 100,000 levels deep took 346 s. With one output it takes 0.75 s.

What would overturn this: none expected. The change keeps the output the same. A throwaway check compared the old and new `stripped` on every element of the 191 XML parts in `fixtures/`, for nine sets of names to remove, plus crafted cases with comments, processing instructions, text and emptied elements. All 468,252 results were equal.
