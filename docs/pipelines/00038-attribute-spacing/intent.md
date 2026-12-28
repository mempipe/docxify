---
status: in-progress
---

# An attribute with wide spacing is edited at the wrong place

## Problem

[Issue #113](https://github.com/mempipe/docxify/issues/113) reports that `roxmltree` 0.21.2 gives the wrong start for an attribute's value when more than 255 bytes surround its `=`. XML allows any amount of space there. The engine uses that start in two places:

- **A copied tracked change gets a new ID.** The export loses the quote before the new ID, so it is not well-formed.
- **A content control is filled.** The new properties cannot be read, so the fill is refused.

No real file that does this is known.

On 2026-12-28 the operator asked to start on #113. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when both edits work whatever the spacing is, and keep the spacing. A test covers each, and fails without the fix.

## Affected users and systems

People who edit a file with such spacing.

## Constraints

None.

## Open questions

None.
