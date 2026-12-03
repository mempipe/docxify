# Replying to a comment with no paragraph ID: decisions

### D1 — The ID is derived when comments are materialized, not stored

Proposed: awaiting operator approval.

The paragraph ID is not a fact in the shared state. Each replica gives it while it materializes comments from the stored facts, in `Comments::build`. The rule is: a comment from the file that an active reply answers gets an ID if its last paragraph has none.

- Every replica reads the same facts, so every replica writes the same ID.
- Undoing the reply removes the reply's facts, so the next materialization gives no ID. The export is then the original package again.
- The ID is given after the engine's own comments are composed, so it can avoid their IDs (D2).

Storing the ID as a fact would add a second copy of something the reply already implies, and undo would have to remove it as well.

### D2 — The ID comes from the comment's ID, moved to the next free value

Proposed: awaiting operator approval.

The ID is the 64-bit FNV-1a hash of the comment's ID, kept to 31 bits. If zero or another paragraph in the comments part has that value, the next value is taken. The taken values are the IDs the comments part held when it was opened, and the IDs of the engine's own comments. The engine records the part's IDs when it reads the part at open, as it records the other numbers a file uses. That record includes a paragraph inside content the engine keeps whole, such as a `w:customXml` block, which has no node of its own.

This is the same hash the engine uses for its own comments' paragraph IDs. The comment's ID is unique within the part, so its text, author and date add nothing to the input.

The specification requires the value to be unique in the part, greater than 0 and less than `0x80000000`. It prescribes no method.

The engine's own comments still take their IDs from their content without this check. A collision with a paragraph ID from the file is possible there, as before this pipeline.

### D3 — A comment with no paragraph is still refused

Proposed: awaiting operator approval.

A comment with no paragraph has nothing to give an ID to. A reply to it would export without a thread, so the command is refused: "has no paragraph, so Word could not thread a reply to it".

## Deferred

- **`w14` is not added to `mc:Ignorable`.** In a comments part that does not declare `w14`, the ID's tag declares it, but the part's `mc:Ignorable` does not list it. [MS-DOCX] §2.2.4 asks for that listing, so that consumers which do not read `w14` may ignore the attribute. The engine's own comments have the same gap. Word reads `w14` and threads the reply. The operator ruled on 2026-12-03 to track this as a follow-up to PR #40. It comes back if a consumer is found that rejects or misreads such a part.

## Verification

- `crates/docx-engine/tests/codec/comments.rs`, `a_reply_gives_a_comment_without_a_paragraph_id_one`. It replies to comment 2 in `comments.docx`. Only comment 2's start tag gains `w14:paraId` before the reply. The `w14:textId` count is unchanged. `commentsExtended.xml` threads the reply to the new ID. Only `document.xml`, `comments.xml` and `commentsExtended.xml` change, and the export validates. A copy of the part with no `w14` declaration gets one on that start tag.
- The same file, `undo_takes_back_a_comment_and_its_parts`: undoing the reply gives back every part's bytes.
- The same file, `comments_that_cannot_be_written_are_refused`: D3.
- `crates/docx-engine-yrs/tests/comments.rs`, `replicas_give_a_comment_without_a_paragraph_id_the_same_one`. Two replicas reply to comment 2 at the same time. After sync their exports are byte-identical and both replies thread to comment 2.
- `crates/docx-engine/tests/codec/comments.rs`, `a_given_paragraph_id_skips_every_id_in_the_part`: the derived value `0601A015` is taken first by a paragraph, then by a paragraph inside a `w:customXml` block. Comment 2 gets `0601A016` both times.
- The new tests failed before the change. The `customXml` case failed when the taken values came from the engine's nodes alone. The D3 test failed with the refusal disabled.
- Word 16.109.1 for Mac opened the reply to "Check this wording." in `complex-mixed.docx`. The reply showed in the comment's thread. Word saved a copy that kept `paraIdParent` pointing to the engine's ID. A reply to comment 2 in `comments.docx` kept its thread the same way.
