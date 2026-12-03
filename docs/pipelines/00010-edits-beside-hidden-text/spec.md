# Edits beside hidden text: decisions

### D1 — Delete and Backspace beside hidden text change nothing

With nothing selected, Delete just before a hidden run and Backspace just after one do nothing. The editor consumes the key, so neither the browser nor a command changes the text. This holds with Track Changes on and off.

Word does the same. With visible `AB`, hidden `secret` and visible `CD`, Word changed nothing for Delete just before `secret` or Backspace just after it, with Track Changes on and off. The same keys beside visible text deleted a character, so the keys reached Word.

The same holds inside a text control. A selection that includes hidden text is deleted as before. Visible text keeps the browser's native deletion, so its character boundaries are unchanged.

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

## Limits

- A line break, tab or picture inserted with `InsertInline` at a hidden run's edge still takes the run's hidden property. Shift+Enter in the editor inserts a break this way. A line break in `ReplaceRange` text follows D2.
- Word-deleting keys, such as Option+Backspace, still let the browser choose the range, which can include hidden text. Word was not checked for them.
- The engine reads whether a source run is hidden from the paragraph style the file gives it. Suppose `SetParagraphStyle` gives a paragraph a style that hides text. Text typed just after a run that the new style hides then stays hidden. Few documents have a paragraph style that hides text, and undo recovers the typed text. Typing already builds the current view. A fix needs the source run's properties under its paragraph's current style. Whether the view's rebuilt paragraph still resolves the source run was not checked.

## Verification

- `crates/docx-engine/tests/codec/format.rs`:
  - `text_typed_at_a_hidden_runs_edge_is_visible_and_keeps_its_other_formatting` types after hidden bold `secret`, at a paragraph's start before hidden italic `LEAD`, and after `LEAD`. Each `Q` is visible with the run's bold or italic, in the view and after reopening the export. The run after `secret` exports as `<w:r><w:rPr><w:b/></w:rPr><w:t>Q</w:t></w:r>`. Undo gives back the original package.
  - `text_typed_or_replaced_inside_hidden_text_stays_hidden`: typing inside `secret`, and replacing its last character, stay hidden.
  - `text_typed_beside_text_a_style_hides_turns_hidden_off`: after a run hidden by a character style, `Q` exports with `<w:vanish w:val="0"/>`.
  - `format_range_refuses_hidden`.
  - `text_typed_at_a_hidden_runs_edge_in_a_plain_text_control_is_visible`: a plain-text control's uniform formatting keeps the typed text's visibility.
- `crates/docx-engine/tests/codec/revisions.rs`, `tracked_text_typed_after_hidden_text_is_a_visible_insertion`: the tracked `Q` is one `w:ins` holding a bold run without `w:vanish`.
- `crates/docx-engine-yrs/tests/editing.rs`, `replicas_show_text_typed_after_hidden_text`: two synced replicas and a third that joins from the saved state show the same visible bold `Q` and export the same bytes.
- `packages/editor/src/editor.test.ts`, "Delete and Backspace beside hidden text erase nothing, as in Word".
- `apps/demo/scripts/browser/hidden.mjs`, alone and in two shared tabs. `fixtures/generated/hidden-text.docx` gained a paragraph that opens with hidden `LEAD`, and a last paragraph whose plain-text control holds `AB`, hidden `secret` and `CD`.
  - Delete before and Backspace after a hidden run, in a line, at a line wrap and in a text control, with Track Changes off and on, leave the export's bytes and the caret unchanged. Delete after the run still deletes the next character.
  - `Q` is visible in the view, on the page and in the export, and undo restores the export, when typed:
    - with the caret just after the run, in a line, at a wrap and in a text control;
    - after a click a little left or right of the run's edge, in a line and at a wrap. The click on the right lands just after the run;
    - after Home, Down or Up into the line that the wrapped run starts, which put the caret just after the run;
    - after ArrowLeft stops before the run;
    - at the start of the paragraph that hidden `LEAD` opens;
    - with Track Changes on, just after the run.
  - In shared tabs, the other tab shows the same.
- The new tests failed before the change, except `text_typed_or_replaced_inside_hidden_text_stays_hidden`, which holds the old behavior. The editor unit test failed for want of `erasesHidden`. With the typing rule disabled, the replica test failed, and 30 of the 111 browser checks failed: every typing case except the click left of the run in a line and ArrowLeft, which land before the run. A click right of the run in a line put the caret just after it. With the editor guard also disabled, every Delete and Backspace check failed.
- `moon check --all`: 21 tasks passed. `node scripts/check-browser.mjs` in `apps/demo`: every feature passed.
