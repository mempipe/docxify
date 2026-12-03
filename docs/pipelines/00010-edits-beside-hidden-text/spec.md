# Edits beside hidden text: decisions

### D1 — Delete and Backspace beside hidden text change nothing

With nothing selected, Delete just before a hidden run and Backspace just after one do nothing. The editor consumes the key, so neither the browser nor a command changes the text. This holds with Track Changes on and off.

Word does the same. With visible `AB`, hidden `secret` and visible `CD`, Word changed nothing for Delete just before `secret` or Backspace just after it, with Track Changes on and off. The same keys beside visible text deleted a character, so the keys reached Word.

The same holds inside a text control. A selection that includes hidden text is deleted as before, except hidden text at its start, which D5 keeps. Visible text keeps the browser's native deletion, so its character boundaries are unchanged.

### D2 — Text inserted at a hidden run's edge is visible

This answers "Whether a click should stop before the hidden run, as the arrow keys do since #16, or the typed text should leave the hidden run." The typed text leaves the hidden run. A click is unchanged. The operator chose this rule on 2026-12-03.

The rule is in the engine, so the editor, API callers, Track Changes and shared editing all follow it:

- `ReplaceRange` with an empty range takes its formatting from a character beside the insertion point, as before.
- If that character is hidden, the inserted text drops only "hidden". Bold, italic, underline, the character style and the link stay.
- If the characters on both sides of the insertion point are hidden, the text stays hidden. That is typing inside a hidden run.
- Replacing a selection keeps the formatting it has today, hidden included.

The engine's `Format` gains `hidden`, so the shared state can record text that is not hidden although its source run is. `FormatRange` refuses `hidden`: showing or hiding text is not an editing command yet.

Word does the same:

- Text typed after hidden bold `secret` was visible and bold.
- Text typed at a paragraph's start, before hidden italic `LEAD`, was visible and italic, and stayed before `LEAD`.
- Text typed after `LEAD` was visible and italic.
- With Track Changes on, text typed after `secret` was visible and bold, and was one tracked insertion.

### D3 — The shared format becomes `docx-engine.yrs/20`

The new "hidden" state is a new key in the shared state. A replica on `docx-engine.yrs/19` would ignore it and show the typed text hidden, while a `/20` replica shows it visible. A replica refuses a state with another format's name, so the two never share a session. A `/19` session cannot be opened by the new engine. The demo keeps no sessions, so nothing stored needs migrating.

### D4 — Home, Up and Down stop before hidden text that opens a line

This settles where the caret goes at the visible start of a line or paragraph that hidden text opens. Before D4, Home, Up and Down put the caret just after the hidden run there, so Backspace did nothing under D1. The operator chose to match Word on 2026-12-03.

- Home puts the caret before hidden text that opens its line. So does Up or Down when it lands at a line's start. The caret is drawn at the start of that line.
- Backspace there deletes what ends the line above: it joins the paragraph to the one above, or deletes the line break or the space before the line. At the start of a text control, the first Backspace leaves the control, as it does without hidden text, and the next one deletes.
- Shift with these keys extends the selection to the same stop, as Shift with the arrows does (00007 D1). So Shift+Home on a line that hidden text opens selects that hidden text, as it does in Word. Deleting that selection keeps the hidden text, as D5 says.
- D1 is unchanged. With the caret just after hidden text, Backspace does nothing, in Word too.
- A click is unchanged, as D2 says. So is Up or Down that lands inside a line.

Word does the same, with Track Changes off and on. The Word version was not recorded. Repeated runs agreed, apart from runs where key presses were lost.

| Case | Where Word's caret goes | What Backspace does |
| --- | --- | --- |
| Home on a paragraph that hidden `LEAD` opens | Before `LEAD` | Joins the paragraph to the one above |
| Home on a line after a manual break, opened by hidden `HID` | Before `HID` | Deletes the break |
| Home on a wrapped line that hidden text opens | Before the hidden run | Deletes the space ending the line above |
| Caret placed just after the hidden run | Stays there | Nothing |

- With Track Changes on, each of those deletions was one tracked deletion.
- Up and Down into those lines also landed before the hidden text. This rests on one complete run per case, because later runs lost every key press.
- Where a click at a line's start lands was not checked.

### D5 — A selection keeps the hidden text at its start

`ReplaceRange` with a non-empty range leaves the hidden characters at the range's start in place, and replaces the rest. The rule is in the engine, so Delete, Backspace, cut and typing over a selection all follow it, as do API callers, Track Changes and shared editing.

- An empty run or a marker, such as a bookmark's start or end, draws nothing. Inside the hidden text it is kept with the hidden text on both sides of it. Right after the hidden text, an end marker is kept with it, together with any empty run before it. Anything else is part of the selection. So a bookmark or field pair is never split by the kept text.
- A hidden field, such as an index entry, is hidden text, so it is kept whole.
- Hidden text in the middle or at the end of the range is deleted as before.
- A range that holds only hidden text deletes nothing.
- Text typed over the range takes its formatting as D2 says for a replacement. After hidden text, the typed text is hidden.
- Typing over a range that holds only hidden text replaces it, as before.
- After Backspace deletes such a selection, the caret is just after the kept hidden text, with Track Changes off and on. A second Backspace there does nothing, as D1 says. The operator chose to match Word on 2026-12-04.

This amends D1's "A selection that includes hidden text is deleted as before." The operator chose to follow Word on 2026-12-03.

Word does the same, with hidden text not shown and Track Changes off and on. The Word version was not recorded.

- Shift+Home from inside `Visible`, then Backspace, deleted `Vis` and kept hidden `LEAD`. The same held after a break and at a line wrap.
- Selecting hidden `secret` and `C`, then Backspace or Delete, deleted only `C`. Selecting `secret` alone deleted nothing.
- Selecting `B`, `secret` and `C`, or `B` and `secret`, deleted all of it.
- Typing `x` over hidden `secret` and `C` kept `secret`, and the `x` was hidden.
- After Shift+Home from inside `Visible`, then Backspace, the caret was just after `LEAD`. With Track Changes on, that is before the tracked deletion. A second Backspace changed nothing. Six runs agreed, and so did the line after a break.

## Limits

- A line break, tab or picture inserted with `InsertInline` at a hidden run's edge still takes the run's hidden property. Shift+Enter in the editor inserts a break this way. A line break in `ReplaceRange` text follows D2.
- Word-deleting keys, such as Option+Backspace, still let the browser choose the range, which can include hidden text. Word was not checked for them.
- A click at a line's start can still put the caret just after hidden text that opens the line, and Backspace there does nothing. Word was not checked for clicks.
- Up or Down that lands inside a line just after hidden text leaves the caret there. Word was not checked for this.
- Typing over a selection that holds only hidden text replaces it, and the typed text is hidden, as D2 records. Word was not checked for this.
- Word was not checked for Shift+Up or Shift+Down on a line that hidden text opens.
- The engine reads whether a source run is hidden from the paragraph style the file gives it. Suppose `SetParagraphStyle` gives a paragraph a style that hides text. Text typed just after a run that the new style hides then stays hidden. Few documents have a paragraph style that hides text, and undo recovers the typed text. Typing already builds the current view. A fix needs the source run's properties under its paragraph's current style. Whether the view's rebuilt paragraph still resolves the source run was not checked.

## Verification

- `crates/docx-engine/tests/codec/format.rs`:
  - `text_typed_at_a_hidden_runs_edge_is_visible_and_keeps_its_other_formatting` types after hidden bold `secret`, at a paragraph's start before hidden italic `LEAD`, and after `LEAD`. Each `Q` is visible with the run's bold or italic, in the view and after reopening the export. The run after `secret` exports as `<w:r><w:rPr><w:b/></w:rPr><w:t>Q</w:t></w:r>`. Undo gives back the original package.
  - `text_typed_or_replaced_inside_hidden_text_stays_hidden`: typing inside `secret`, and replacing its last character, stay hidden.
  - `text_typed_beside_text_a_style_hides_turns_hidden_off`: after a run hidden by a character style, `Q` exports with `<w:vanish w:val="0"/>`.
  - `format_range_refuses_hidden`.
  - `deleting_a_selection_keeps_hidden_text_at_its_start_as_word_does`, `a_tracked_deletion_skips_hidden_text_at_the_selections_start` and `typing_over_a_selection_that_starts_with_hidden_text_keeps_it_and_types_hidden` (D5). Each failed before D5.
  - `units_that_draw_nothing_do_not_split_the_hidden_text_at_a_selections_start`: between hidden `FIRST` and `CD` sits one of these:
    - a bookmark around hidden `SECOND`;
    - an empty run before hidden `SECOND`;
    - a bookmark around hidden `SECOND` and an empty run;
    - a hidden index entry field;
    - a bookmark around visible `vis`;
    - a visible field.

    Deleting, tracked deleting and typing over `FIRST` through `C` keep the hidden text and are not refused. Track Changes cannot delete a complex field, so the visible field case leaves tracked deletion out. The first two cases failed when the scan stopped at the unit that draws nothing, and the last two when it kept every marker after the hidden text. The third failed when the end-marker scan stopped at the empty run. The fourth failed when the field's instruction run was read by its paragraph's properties.
  - `text_typed_at_a_hidden_runs_edge_in_a_plain_text_control_is_visible`: a plain-text control's uniform formatting keeps the typed text's visibility.
- `crates/docx-engine/tests/codec/revisions.rs`, `tracked_text_typed_after_hidden_text_is_a_visible_insertion`: the tracked `Q` is one `w:ins` holding a bold run without `w:vanish`.
- `crates/docx-engine-yrs/tests/editing.rs`, `replicas_show_text_typed_after_hidden_text`: two synced replicas and a third that joins from the saved state show the same visible bold `Q` and export the same bytes.
- `packages/editor/src/editor.test.ts`, "Delete and Backspace beside hidden text erase nothing, as in Word".
- `apps/demo/scripts/browser/hidden.mjs`, alone and in two shared tabs. `fixtures/generated/hidden-text.docx` gained a paragraph that opens with hidden `LEAD`, followed by a line break and hidden `HID`, and a last paragraph whose plain-text control holds `AB`, hidden `secret` and `CD`.
  - Delete before and Backspace after a hidden run, in a line, at a line wrap and in a text control, with Track Changes off and on, leave the export's bytes and the caret unchanged. Delete after the run still deletes the next character.
  - `Q` is visible in the view, on the page and in the export, and undo restores the export, when typed:
    - with the caret just after the run, in a line, at a wrap and in a text control;
    - after a click a little left or right of the run's edge, in a line and at a wrap. The click on the right lands just after the run;
    - after Home, Down or Up into the line that the wrapped run starts, which put the caret before the run (D4);
    - after ArrowLeft stops before the run;
    - at the start of the paragraph that hidden `LEAD` opens;
    - with Track Changes on, just after the run.
  - D4: Home on a wrapped line, on a line after a break and on a paragraph that hidden text opens puts the caret before the hidden text, drawn on that line. With Track Changes off, Backspace there then deletes exactly the space, the break or the paragraph mark; with it on, Backspace changes the export. Undo restores the export. Each holds with Track Changes off and on. These checks failed before D4: Home left the caret just after the hidden text, and Backspace changed nothing.
  - D5: Shift+Home on a wrapped line, on a line after a break and on a paragraph that hidden text opens, then Backspace or typing `x`, keeps every hidden character in the view and in the export outside tracked deletions. The typed `x` is hidden. Undo restores the export. Each holds with Track Changes off and on, alone and in two shared tabs. With D5's engine rule disabled, 24 of these checks failed.
  - D5: after that Backspace, the caret is just after the kept hidden text, and a second Backspace leaves the export unchanged. With Track Changes on, this failed before the editor placed the caret past the kept hidden text: the caret was before it, and the second Backspace deleted.
  - With Track Changes on, Backspace over text just typed before a hidden run removes it and leaves the caret before the run, so Backspace again deletes. This failed when the caret skipped hidden text that followed the removed typing, rather than only hidden text the range began with.
  - In shared tabs, the other tab shows the same.
- The new tests failed before the change, except `text_typed_or_replaced_inside_hidden_text_stays_hidden`, which holds the old behavior. The editor unit test failed for want of `erasesHidden`. With the typing rule disabled, the replica test failed, and 30 of the 111 browser checks failed: every typing case except the click left of the run in a line and ArrowLeft, which land before the run. A click right of the run in a line put the caret just after it. With the editor guard also disabled, every Delete and Backspace check failed.
- `moon check --all`: 21 tasks passed. `node scripts/check-browser.mjs` in `apps/demo`: every feature passed.
