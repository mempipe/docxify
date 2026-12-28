# Decisions on listing comment paragraph IDs as ignorable

### D1 — The paragraph that gets the ID lists `w14` itself

Proposed: awaiting operator approval.

The start tag that gets a `w14:paraId` also gets `mc:Ignorable="w14"`. The engine does this always, even where the part's root already lists `w14`.

- **The standard allows it.** ECMA-376 Part 3 §9.2 lets a reader ignore an attribute when its namespace is listed on "the element having this attribute or of an ancestor element". Part 3 A.1.2 shows a listing repeated on a nested element.
- **It reaches no further than that paragraph.** A listing covers the element it is on and everything inside. So `w14` markup the file already had in that paragraph becomes ignorable too, with its bytes unchanged. Issue #41 expected an edit to the part's root, which would do the same to the whole part.
- **There is no case to detect.** Files from Word usually list `w14` at the root already, and there the listing adds nothing. Leaving it out would mean reading the root's list each time. It costs 19 bytes on each new comment paragraph. The tag also stops repeating the root's declaration of `w14`, so in those files it gets shorter.
- **A paragraph that already has a list keeps it.** `w14` is added at its end, because an element cannot have the attribute twice. A list that already names `w14` then names it twice, which Part 3 §7.2 does not forbid.

Word 16.115.3 for Mac was measured on 2026-12-28:

| Comments part | Word |
| --- | --- |
| An element Word does not know in a comment's paragraph, with its namespace listed on that paragraph | Opens |
| The same, not listed | "Word found unreadable content" |
| The engine's reply to a comment with no ID, in each of the eight parts below | Opens, and a copy Word saved keeps the thread |

The first two rows show that Word reads a list on a paragraph. The eight parts are those of the test `a_paragraph_id_can_be_ignored_whatever_its_part_lists`:

- `w14` listed, declared only, and not declared.
- No compatibility markup.
- The prefixes `w14` and `mc` bound to other namespaces.
- Elements without a prefix, and `w` bound to the extension.
- A paragraph with its own list, written plainly and with 300 spaces before the equals sign.

Word itself does not need the listing for `w14:paraId`. It opened the file and kept the thread without it. No reader that does need it was found or tested.
