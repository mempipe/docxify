---
status: in-progress
---

# Replying to a comment with no paragraph ID

## Problem

The engine refuses a reply to a comment whose last paragraph has no `w14:paraId`. A comment from a producer that writes no paragraph IDs therefore cannot be replied to. [Issue #8](https://github.com/mempipe/docxify/issues/8) reproduced this in the demo: replying to "Check this wording." in `fixtures/generated/complex-mixed.docx` shows "Comment 0 has no paragraph ID, so Word could not thread a reply to it."

[MS-DOCX] threads a reply through the `commentsExtended` part. Its `paraIdParent` names the `paraId` of the last paragraph of the comment it answers. A `paraId` must be unique within its part, and greater than 0 and less than `0x80000000`. The specification prescribes no method for choosing one. The issue links each rule.

On 2026-12-03 the operator started work on issue #8. This records that request as approval and moves the pipeline to in-progress. Acceptance remains with the operator.

## Proposed outcome

The outcome is true when:

- A reply to a comment whose last paragraph has no paragraph ID is accepted. The reply to comment 2 in `fixtures/generated/comments.docx` is the test case.
- The exported `commentsExtended` part threads the reply to an ID given to that paragraph, and the export validates.
- Every replica in a shared session writes the same ID, and the ID is unique within the comments part.
- Undoing the reply removes the ID.
- The export changes only what the reply needs:
  - the ID is added to that one start tag, with a `w14` declaration there if the part lacks one;
  - no other paragraph gains an ID;
  - existing IDs and comment numbers are kept;
  - untouched parts stay byte-identical;
  - no `w14:textId` is written.
- Word opens the result and shows the reply in the comment's thread.

## Affected users and systems

People replying to comments in documents from producers that write no paragraph IDs, through the core engine, the replica and the editor built on them.

## Constraints

- Follow the published [MS-DOCX] specification rather than what Word is seen to do. Word renumbering comments and giving every paragraph an ID is not required.
- The ID cannot be random per replica.
- Out of scope: adding `commentsIds.xml` entries for comments the engine creates when a file already has that part.
