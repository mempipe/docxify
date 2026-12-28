# Decisions on listing comment paragraph IDs as ignorable

### D1 — The paragraph that gets the ID lists `w14` itself

Proposed: awaiting operator approval.

The start tag that gets a `w14:paraId` also gets `mc:Ignorable="w14"`. The engine does this always, even where the part's root already lists `w14`.

- **The standard allows it.** ECMA-376 Part 3 §9.2 lets a reader ignore an attribute when its namespace is listed on "the element having this attribute or of an ancestor element". Part 3 A.1.2 shows a listing repeated on a nested element.
- **Only that tag changes.** Issue #41 expected an edit to the part's root. That would change how readers treat extension markup elsewhere in the part, which the engine did not write.
- **There is no case to detect.** Listing it only where the root does not would mean reading the root's list each time. The cost of not doing so is one short attribute on each new comment paragraph. The tag no longer repeats a declaration of `w14` that the root has, so in most files it gets shorter.
- **A paragraph that already has a list keeps it.** `w14` is added to it, because an element cannot have the attribute twice.

Word 16.115.3 for Mac was measured on 2026-12-28:

| Comments part | Word |
| --- | --- |
| An element Word does not know in a comment's paragraph, with its namespace listed on that paragraph | Opens |
| The same, not listed | "Word found unreadable content" |
| The engine's reply to a comment with no ID, in each of the six parts below | Opens, and a copy Word saved keeps the thread |

The first two rows show that Word reads a list on a paragraph. The six parts are those of the test `a_paragraph_id_can_be_ignored_whatever_its_part_lists`: `w14` listed, declared only, and not declared; no compatibility markup; the prefixes `w14` and `mc` bound to other namespaces; and a paragraph with its own list.

Word itself does not need the listing for `w14:paraId`. It opened the file and kept the thread without it. No reader that does need it was found or tested.
