# Plan

Steps 1 to 3 are built. Steps 4 to 9 are not. This plan was written from reading the package and the demo on 2026-12-04.

## What exists to build on

- `Surface` (`packages/editor/src/surface.ts`) draws the pages and takes the keyboard. It already exposes every command the toolbar needs: `format`, `style`, `list`, `startLink`, `link`, `startComment`, `comment`, `reply`, `table`, `picture`, `fill`, `updateFields`, `updateFieldResults`.
- `EditorEvents.formatting` (`editor.ts:424`) already reports what the selection shows and whether the caret is in a table.
- `ReplicaSession` (`collab.ts:57`) is the one place edits, undo and redo pass through.
- `Surface.pages` holds the laid-out pages, so a page number and count need no engine work.
- The painter (`paint.ts:283`) draws balloons, with a Reply button on each comment.
- All of the demo's interface is in `apps/demo/web/index.html` and `browser-demo.ts`. Its link, comment and form-field popups move into the package.
- The browser checks find controls by `id`: `#file`, `#view`, `#track`, `#refreshfields`, `#style`, `#notice`, `#fillfield`, `#link`, `#download`, `#comment`, `#bold`.

## Steps

Each step leaves `moon check --all` passing. Tests come with the behaviour they protect.

1. **View-only in the session and the surface (D5).**
   - `ReplicaSession` takes a mode. In view-only, `apply`, `undo` and `redo` refuse.
   - `Surface.open` takes the mode. View-only draws no caret and does not open form fields.
   - Test first, in `editor.test.ts`: a view-only session leaves the exported document byte-identical after `apply`, `undo` and `redo`.
2. **Stable colours (D9).** One name-to-colour function, used by `markup.ts` and `collab.ts`. Test first, in `layout.test.ts`: adding a comment by a new author leaves every other author's colour as it was.
3. **Zoom and the narrow window (D10).** `Surface` takes a zoom, and `.pages` centres only when it fits. Browser check first: at 820px wide the page's left edge is reachable, and a click at 150% zoom places the caret on the word clicked.
4. **React in the package (D2).** Add the dependencies, `.tsx` compilation under `src/ui/`, and an export for it. The existing modules and their Node tests are untouched, because Node runs them with types stripped and cannot run `.tsx`.
5. **The interface (D2, D7, D8, D11).** One `DocxEditor` component that owns a `Surface` and renders:
   - the toolbar, with the mode switch and its lock
   - the link, comment and form-field popups, moved from the demo
   - the toast for refusals
   - the status bar, with the page number, page count, zoom and Fit width
   - the neutral stylesheet, and the balloons' class names and properties
6. **The demo page (D3, D12).** Rewrite `apps/demo/web` on `DocxEditor`: the header, the sample list, Open, Download, the people list, the alone or shared choice, the Mempipe token values for light and dark, and a theme that follows the system setting.
7. **Rooms and the viewer role (D1, D6).** The share request, the edit key, read-only connections, and the two addresses. Check first, in `collab-check.ts`: a connection without the key sends an update and the room's state does not change.
8. **The browser checks.** Change `scripts/browser/harness.mjs` and the checks to find the moved controls. Add checks for view-only, a disabled control's reason, and the toolbar's height with the caret in and out of a table.
9. **Documents.** `packages/editor/README.md`, `apps/demo/README.md`, and the Read-only viewing row in `docs/parity.md`.

Steps 1 to 3 change no interface and can merge on their own. Whether they do is the operator's call.

## Verified so far

Run on 2026-12-04 at the commit that added zoom.

| Step | Check | Result |
| --- | --- | --- |
| 1 | `packages/editor/src/session.test.ts`: a view-only session refuses `apply`, `undo` and `redo` | Passes. Two of its three tests failed before the change. |
| 1 | `scripts/browser/view.mjs`: typing, deleting, pasting, cutting and formatting change nothing, the export is the same, copy works, another person's edit arrives | 13 checks pass. The focus check failed until the surface focused the view itself. |
| 2 | `layout.test.ts`: an author who appears earlier moves nobody's colour | Passes. It failed against colours given in order. |
| 3 | `scripts/browser/zoom.mjs` at 820px wide: the page's left edge is in reach, the page is drawn at the zoom, and a click places the caret under it at 100%, 150% and 50% | 20 checks pass. The left-edge check failed before the change. |
| 1 to 3 | `moon check --all` | All 21 tasks pass. |
| 1 to 3 | `moon run demo:browser` | All 22 features pass. |

Settled from the risks below:

- Positions under zoom. The painter already converts between page and screen by the drawn size, so only the hidden input box needed the zoom.
- Copying in view-only. ProseMirror focuses only an editable view, so the surface focuses a viewer's view itself.

Not yet checked: a real ⌘C in view-only. The check sends a copy event to the view, which proves the view answers it once focused.

## Verification still to do

Each row names the check that will cover an item of the intent's proposed outcome. None of these has been run unless the table above says so.

| Outcome | Check |
| --- | --- |
| The package provides its own toolbar, cards and status bar | The demo's page imports them from the package and defines none. Read in review. |
| Built on Base UI, no Mempipe styling in the package | `rg -i "mempipe|geist" packages/editor/src` finds only the package's own name. |
| A host can restyle without changing the package | The demo's stylesheet is the proof. A browser check reads a toolbar button's computed colour in both themes. |
| Three modes, host-chosen and lockable | Browser check: each mode, and the switch absent when locked. |
| View-only changes nothing | Step 1's test, and a browser check that types, pastes, cuts and drops, then compares the exported document. |
| View-only still selects, copies, follows links | Browser check. |
| A viewer cannot change a shared document | Step 7's check in `demo:collab`. |
| The toolbar keeps one height | Browser check, caret in and out of a table, at 1440px and 820px. |
| Disabled with a reason, refusals do not move the page | Browser check: the reason's text, and the page's top before and after a refusal. |
| Undo, redo, page number and count | Browser check. |
| Cards beside the page at their text | The existing comment and tracked-change checks, and by eye against the canvas. |
| One stable colour per person | Step 2's test, and a browser check that a person's caret and comment share a colour. |
| No part of the page out of reach, fit width, zoom | Step 3's check, also at 390px. |
| The demo's header, samples, Open, Download, people, alone or shared | Browser check. |
| The root address is not a shared room | `demo:collab`: `GET /` does not redirect to a room. |
| Looks as the canvas does, light and dark | By eye in Chrome, both themes, beside the canvas. The operator confirms. |
| Everything still works | `moon check --all` and `moon run demo:browser`. |

## Risks to settle early

- **Positions under zoom.** Hit-testing and popup placement read drawn positions. Step 3 finds out before any interface depends on it.
- **Copying in view-only.** The hidden input views take focus so the clipboard works. View-only must keep copy working without them accepting input. Step 1 finds out.
- **Undo and redo buttons.** The replica reports whether an undo happened, not whether one is available. If it cannot say, the buttons stay enabled and do nothing when there is nothing to undo.
