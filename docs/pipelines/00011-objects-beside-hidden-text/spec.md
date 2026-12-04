# Objects inserted beside hidden text: decisions

### D1 — A line break or picture follows 00010 D2

`InsertBreak` and `InsertPicture` with an empty range take their formatting as `ReplaceRange` does under 00010 D2:

- The formatting comes from a character beside the insertion point, as before.
- If that character is hidden, the object drops only "hidden". Bold, italic, underline, the character style and the link stay.
- If the characters on both sides of the insertion point are hidden, the object stays hidden.
- Replacing a selection keeps the formatting it has today, hidden included.

The two commands and `ReplaceRange` share one rule in the engine, so the editor, API callers and shared editing all follow it. Shift+Enter in the editor sends `InsertBreak`, so it needs no editor change. The engine has no `InsertInline` command. The issue's name covers these two commands.

Before this, a line break or picture inserted at a hidden run's edge kept the run's hidden property, a limit 00010 recorded. The shared format stays `docx-engine.yrs/20`. Objects already record "hidden" under the key 00010 D3 added, and only the value an insertion writes changes.

Word does the same. Word 16.115.3 for Mac was used, with hidden text not shown. The document held visible `AB`, hidden bold `secret` and visible `CD`, then hidden italic `LEAD` and visible `Visible`.

| What was inserted | After `secret` | At the paragraph's start, before `LEAD` | After `LEAD` |
| --- | --- | --- | --- |
| A line break, typed as Word's manual line break character | Visible, bold | Visible, italic | Visible, italic |
| A picture pasted from the clipboard | Visible, bold | Visible, italic | Visible, italic |
| A tab, typed | Visible, bold | Visible, italic | Visible, italic |
| `Q`, typed, as a control | Visible, bold | Visible, italic | Visible, italic |

- Word was driven through AppleScript's `type text` and `paste object` on the selection. Key presses could not be sent, because the shell lacked Accessibility access.
- The typed `Q` matched 00010 D2 in all three places. This is the evidence that the scripted path takes the same formatting as a key press.
- `make new inline picture`, Word's scripted picture insertion, did not follow the rule. It took the formatting of the character after the insertion point. So the picture was hidden and italic before `LEAD`, and plain after `secret` and after `LEAD`. A person's paste follows the rule, so the engine follows the paste.
- Between two hidden characters was not checked. Word moved a scripted insertion point inside hidden text to before the hidden run.
- With Track Changes on was not checked.

No engine command inserts a tab: `ReplaceRange` refuses tab characters. The tab row is recorded for when one does.

## Verification

- `crates/docx-engine/tests/codec/format.rs`, `a_break_or_picture_at_a_hidden_runs_edge_is_visible_and_keeps_its_other_formatting`. It inserts a break, then a picture, at each of these points:
  - after hidden bold `secret`;
  - at a paragraph's start, before hidden italic `LEAD`;
  - after `LEAD`;
  - inside `secret`;
  - over a selection from just after `secret` through `C`.

  The object's run is visible with the run's bold or italic. Inside `secret` and over the selection, it stays hidden and bold. The same holds after reopening the export. Undo gives back the original package. The test failed before the change, on the break after `secret`. The selection case fails when the rule is applied to a replacement.
- `apps/demo/scripts/browser/hidden.mjs`, alone and in two shared tabs. Shift+Enter just after a hidden run in a line moves the caret down a line. The export gains one break, and it is visible. The other tab exports the same breaks. Undo restores the export. Before the change, 4 of these checks failed: the caret stayed on its line, and the new break exported hidden.
- `moon check --all`: 21 tasks passed. `node scripts/check-browser.mjs` in `apps/demo`: every feature passed.
