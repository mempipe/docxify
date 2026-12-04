# Plan

All nine steps are built. The outcome is checked below, item by item. One item needs the operator's eye: how the demo looks beside the canvas.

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

## Verification

Run on 2026-12-04 at the commit that rebuilt the demo. The machine was busy with other work, so the times the checks print say nothing about speed.

| Outcome | Check | Result |
| --- | --- | --- |
| The package provides its own toolbar, cards and status bar | `apps/demo/web/browser-demo.tsx` imports `DocxEditor` and defines no editing control | Read in the diff |
| Built on Base UI, no Mempipe styling in the package | `rg -il "mempipe|geist" packages/editor/src` | No match |
| A host can restyle without changing the package | `apps/demo/web/theme.css` sets the `--docxify-*` properties | Seen in Chrome in both themes |
| Three modes, host-chosen and lockable | `scripts/browser/interface.mjs` | Passes: viewing, the switch back, and a keyless address that opens locked |
| View-only changes nothing | `packages/editor/src/session.test.ts`, `scripts/browser/view.mjs` | Pass. The session tests failed before the change |
| View-only still selects and copies | `view.mjs` | Passes. It sends a copy event to the focused view, not a real ⌘C |
| A viewer cannot change a shared document | `web/collab-check.ts`: a viewer's session refuses, and an update a rogue client sends reaches nobody and is not stored | Passes. It failed with the server's read-only line removed |
| The toolbar keeps one height | `interface.mjs`, caret in and out of a table, at 1440px and 820px | Passes |
| Disabled with a reason, refusals do not move the page | `interface.mjs` | Passes |
| Undo, redo, page number and count | `interface.mjs` | Passes |
| Cards beside the page at their text | The existing `comment`, `track`, `tracked_move` checks | Pass. The look was seen in Chrome |
| One stable colour per person | `layout.test.ts`, and `interface.mjs` for the caret and the header | Pass. The layout test failed before the change |
| No part of the page out of reach, fit width, zoom | `scripts/browser/zoom.mjs` at 820px, and a probe at 390px | Passes. At 390px the page and balloons fit the window |
| The demo's header, samples, Open, Download, people, alone or shared | `interface.mjs`, `editing.mjs`, `style.mjs` | Pass |
| The root address is not a shared room | `collab-check.ts` | Passes |
| Looks as the canvas does, light and dark | Screenshots from headless Chrome at 1440px in both themes, beside the canvas | Close, with the departures in D13. The operator confirms |
| Everything still works | `moon check --all`, `node scripts/check-browser.mjs` | All 21 tasks pass. All 23 browser features pass, 2,368 checks |

Not checked:

- A real phone. The 390px result is from a desktop Chrome window made narrow.
- A real ⌘C in view-only.
- Safari and Firefox. The checks run in Chrome only, as before.
- `scripts/bench-editor.mjs`. It was changed to ask for a room and was not run.
- The first of the two interface commits by itself. It removed the old page's script before the next commit added the new one, so only the pair was checked.

## Changed after review

Each is covered by a check that was seen failing without the fix.

- **One owner for read-only.** A session the server made read-only has `canEdit` false and stays view-only whatever a host's `mode` asks. Before, the component overwrote the connection's read-only flag from `mode`. `session.test.ts`, and the viewer case in `interface.mjs`.
- **A destroyed surface detaches from its session.** A host can mount, unmount and mount again on one session, as React's Strict Mode does. Before, the session kept redrawing destroyed views and threw. `session.test.ts`, and `interface.mjs`.
- **Nothing is typed while a document is being shared.** Before, text typed between pressing Shared and the room opening was shown and then lost. The demo now holds the editor at Viewing, with no mode switch, until the room opens, so no change of mode or name reopens it. `interface.mjs`, with the share request held open.
- **One palette.** It is an option of `alone` and `connect`, and reaches balloons, carets and `Presence`. `User` no longer carries a colour nobody read.
- **A room has a name and one way in.** `POST /share?name=` takes the document's bytes. Everyone who opens the room sees the name it was shared with. The checks post a sample's bytes, so the server's `?fixture=` branch is gone.
- **A room that is gone is said.** `connect` reports the status `"refused"`, and the demo's header says so and stops offering its links. `collab-check.ts` covers the status. The header's wording was not driven in a browser.
- **Every disabled control explains itself the same way.** The style list and the Table and Fields menus stay focusable and give their reason as a tooltip and a description, as the buttons do.
- **The component carries the pages' rules,** so a host loads one stylesheet.
- **The mode switch is in the status bar (D15).** A change of mode no longer moves the page at 1440px or 820px. `interface.mjs` measures the toolbar and the page's top in each mode.
- **The toolbar is one row that scrolls sideways (D16).** A change of mode no longer moves the page at 390px either. `interface.mjs` measures each mode there, and scrolls the row to its last tool. An end with tools out of sight fades, and a mouse wheel over the row scrolls it. Before, at 683px the last menu lay wholly past the edge with no sign, and a wheel did nothing. `interface.mjs` checks both at that width.
- **The status bar stays one row, and the chosen mode is plain to see.** A long name in the suggesting sentence is cut short with an ellipsis instead of wrapping the bar. The chosen mode has its own ink and a line under it. The viewing bar takes its height from the button size, so a host that changes that size keeps the bars equal. `interface.mjs` checks all three, with a long name and a larger button.
- Smaller: the style list shows the default style before the first caret, the header of a shared document says its edits reach the room, and a narrow editor drops its hint sentences.

## What the browser checks changed

The intent allows the browser check to change "only where it names a control that moved". These changes go further, and each follows from a decision:

- **Controls by name.** The checks find the editor's controls by their `data-docxify` names, and open the Table, Fields and style lists as a person does.
- **Track changes.** The checks switch modes where they pressed the Track changes button.
- **Disabled controls (D11).** The fields check now expects the Fields menu to be off while suggesting, then asks the editor directly and expects its refusal.
- **Rooms (D6).** The harness asks the server for a room for the shared half of each feature. The collaboration check expects a room to be gone after a restart, where it expected a sample's room to be restored.
- **Loading (D14).** The style check expected Download during a switch to give the old file. It now expects the file the header names.

## Risks, as they turned out

- **Positions under zoom.** The painter already converted between page and screen by the drawn size. Only the hidden input box needed the zoom.
- **Copying in view-only.** ProseMirror focuses only an editable view, so the surface focuses a viewer's view itself.
- **Undo and redo buttons.** The replica cannot say whether an undo is available, so the buttons stay on and do nothing when there is nothing to undo.
- **A surface that outlives its session.** For one render after the session changes, the component still held the destroyed surface, and setting its mode threw. The component now checks that the surface is the open one.
