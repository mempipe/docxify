---
status: in-progress
---

# Deeply nested compatibility markup aborts the process

## Problem

[Issue #102](https://github.com/mempipe/docxify/issues/102) reports that `docx-engine` 0.3.0 still overflows the stack on a DOCX with deeply nested compatibility markup (`mc:AlternateContent`). It was confirmed in a release build on a 2 MiB thread stack. A stack overflow aborts the whole process, so a shared worker loses the other work in flight. The browser reader recovered and opened another file.

The node-depth limit from #95 does not catch it. Compatibility markup can nest without adding document nodes, and the walk over it in `docx-engine/src/controls.rs` recurses once per level.

On 2026-12-18 the operator asked to start work on #102. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Opening a document with deeply nested compatibility markup either succeeds or returns a normal document error, and the process stays usable.
- An isolated native release regression test covers it on a 2 MiB thread stack, and opens an ordinary document in the same process afterwards.
- Ordinary compatibility markup still selects the same content, and the #95 limit and refusal tests still pass.
- The browser reader handles the same document without a fatal trap, and opens another document afterwards.

## Affected users and systems

Services that open uploaded DOCX files with `docx-engine`. People opening such files in `@mempipe/docxify-editor`.

## Constraints

- The fix ships as 0.3.1, independently of the broader work in #96 to support any document depth.

## Open questions

None.
