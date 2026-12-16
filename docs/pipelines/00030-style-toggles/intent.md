---
status: in-progress
---

# Text hidden by two styles

## Problem

[Issue #98](https://github.com/mempipe/docxify/issues/98) reports that the engine overrides toggle properties across style levels. A paragraph style and a character style can each hide text. Applied together they should make it visible, but the editor still hides it.

The operator asked to start #98 in batches on 2026-12-13, beginning with style resolution.

## Proposed outcome

The engine resolves supported toggle properties according to ECMA-376 Part 1 §17.7.3. Inspection and editing agree about the formatting a run inherits. A test covers text whose visibility depends on two styles.

## Affected users and systems

People reading and editing styled documents and programs inspecting them.

## Constraints

Preserve direct formatting and the original markup on unchanged export. Keep overlapping conditional formats within one table style level.

## Open questions

None.
