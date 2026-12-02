# The caret beside hidden text

### D1 — Hidden text is no caret stop

This answers "Decide whether the arrow keys should step over a hidden run in one press." Yes, as Word does.

- One press of ArrowRight before a hidden run crosses the run and the next visible character. At a paragraph's end it goes to the next paragraph. At the story's end it does not move the caret.
- ArrowLeft that would land just after a hidden run stops before the run instead.
- Shift with either key extends the selection to the same stops.

The caret stops before hidden text because typing there stays visible, except at a paragraph's start. Typing just after a hidden run joins that run, so the typed text is hidden too. In Chrome, typing `Q` after the first hidden run of `fixtures/generated/hidden-text.docx` stored `HIDDENQ` as hidden text.

Word 16.109.1 for Mac, with hidden text not shown, was driven by real key presses through System Events. Positions are Word's character offsets.

| Case | Presses | Word's caret |
| --- | --- | --- |
| `AB`, hidden `secret`, `CD`, inside a line | Right from 1 | 2, then 9 |
| The same | Left from 9 | 2, then 1 |
| `hidden-text.docx`, first run, inside a line | Right from 3, then Left | 4, 11, 12, then 11, 4, 3 |
| `hidden-text.docx`, the run at Word's first wrap | Right from 202, then Left | 203, 204 on the next line, 211, then 204 on the next line, 203, 202 |
| `hidden-text.docx`, the run ending the paragraph | Right from 593, then Left | 594, 601 in the next paragraph, 602, then 601, 594, 593 |
| `EF`, hidden `TAIL`, ending the document | Right from 9, before `TAIL` | 9, unmoved |

Typing at Word's stop before the run gave visible text, including before `TAIL` and before hidden `LEAD` at a paragraph's start. Word's automation occasionally dropped a key press, so each sequence was repeated until a run completed. The table records completed runs only.

### D2 — A caret before or inside hidden text is drawn with the text after it

The page draws such a caret where the visible text after the hidden run starts. At a line wrap, that is the start of the next line. Word drew its caret before the run at the wrap on the next line. Word also reported the hidden characters there.

A caret placed at the end of a line, as End or a click does, stays at that line's end until the person moves it. An edit that only shifts it, such as a peer's typing earlier in the story, leaves it there. An inline control's edge at a wrap keeps its own rule from 00006: the caret stays on the line it left.

## Limits

- A click can still put the caret just after a hidden run, where typing becomes hidden. A click a little right of the run's edge in `hidden-text.docx` did this. Word kept text typed at that position visible. This is [issue #17](https://github.com/mempipe/docxify/issues/17).
- Home, and Up or Down into a line's first column, can put the caret just after a hidden run that starts the line. Typing there becomes hidden. It is tracked in [issue #17](https://github.com/mempipe/docxify/issues/17#issuecomment-7341168019).
- Typing at a paragraph's start before a hidden run joins that run, so the typed text is hidden. Word 16.109.1 for Mac kept a `z` typed before hidden `LEAD` visible. It is tracked in [issue #17](https://github.com/mempipe/docxify/issues/17#issuecomment-7341168019).
- Delete and Backspace beside a hidden run are [issue #9](https://github.com/mempipe/docxify/issues/9). In Word 16.109.1 for Mac, Delete just before hidden `secret` changed nothing.
- ArrowLeft from just after a hidden run crosses it and then moves as the browser does. If one visible character separates two hidden runs, the caret can stop after the earlier run. It is tracked in [issue #17](https://github.com/mempipe/docxify/issues/17#issuecomment-7341168019).
