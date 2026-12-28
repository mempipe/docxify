---
status: in-progress
---

# Comment paragraph IDs are not listed as ignorable

## Problem

[Issue #41](https://github.com/mempipe/docxify/issues/41) reports that the engine can write a `w14:paraId` into a comments part whose root does not list `w14` in `mc:Ignorable`. `w14` is an extension that ECMA-376 does not define. A reader that does not know it may then reject the part. Such a reader may ignore the attribute only where `w14` is listed (ECMA-376 Part 3 §7.2 and §9.2). [MS-DOCX] §2.2.4 requires the listing.

It happens in two places:

- A new comment or reply, in a part the file already had.
- A comment with no paragraph ID, when someone replies to it.

No reader has been found that rejects such a part. 00009 deferred it for that reason. 00029 D6 later recorded it as a gap against the standard, and #98 puts it first in its suggested order.

On 2026-12-28 the operator asked to start work on #41. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- Every `w14:paraId` the engine writes in a comments part is declared ignorable there, whatever the part's root declares or lists.
- Word opens the exported file without a repair prompt, and keeps the reply in its thread.
- Undoing the comment or reply gives back the original package.
- A regression test covers it, and fails without the fix.

## Affected users and systems

Programs other than Word that read files docxify exports.

## Constraints

- Extension markup the file already had, and does not list, is left as it is.

## Open questions

None.
