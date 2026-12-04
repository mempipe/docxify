---
status: in-progress
---

# Editor and demo redesign

## Problem

The editor works, but it has no interface of its own. Everything a person presses lives in the demo page, as one bar of unstyled browser buttons. A host other than the demo gets pages and nothing else.

On 2026-12-04 the operator asked for a redesign: "review the editor and demo ... redesign the editor and demo ... do take note to support both edit and view only mode. make sure it looks modern and productive". The operator chose the Mempipe design system as its base. The operator then settled these points:

- Asked whether view-only should be a setting the host passes or a role the shared server enforces: "both".
- The interface belongs to the editor package: "this should be under editor package".
- On the design system: "only its token, use base ui, and style it in demo to looks more like mempipe design system, allow styling from consumer, on editor, do not implement mempipe design system in editor package."
- On the dark theme: "yes support dark theme".
- Accept and Reject on every change, and hiding markup, which the canvas shows, go to a later pipeline.

An audit of the running demo on the same day found these problems:

- **No view-only mode.** The editor always takes the keyboard. `docs/parity.md` lists read-only viewing as missing. On the shared server, everyone who connects can edit.
- **The bar changes size.** Putting the caret in a table adds seven buttons and about doubles the bar's height. Each refusal message is added to the bar and removed five seconds later, so the page moves twice and a click can land on the wrong line.
- **A narrow window cuts the page off.** At 820px wide the left of the page is out of reach, even when scrolled fully left.
- **Instructions stand in for an interface.** A 13-line paragraph of shortcuts does the job of labelled controls.
- **Buttons fail after they are pressed.** With Track changes on, formatting, lists, links, tables and pictures are refused, but their buttons stay live.
- **A person's colour is not stable.** Posting one comment changed every author's colour. A person's caret colour differs from the colour on their changes and comments.
- **The document has no name on screen**, no page number and no page count. Undo and redo have no buttons.
- **The samples are hidden.** A sample opens only by typing its path into the address.
- **The server's root address opens a shared room.** A first visitor edits a document that anyone on the port can read and change.

## Proposed outcome

The design is the canvas the operator reviewed on 2026-12-04, "Docxify Editor Redesign": <https://claude.ai/artifact/N1bSLTuM4MkrMu4vk5Z1Bo>. The link is private to the operator. The outcome is true when:

- The editor package provides its own toolbar, review cards and status bar. A host gets them without copying the demo.
- The package's controls are built on Base UI. The package carries no Mempipe styling.
- A host can restyle the editor's interface without changing the package. The demo does this to match the Mempipe design system, using that system's tokens.
- The editor has three modes: editing, suggesting and view-only. The host chooses the mode. The host can also lock it, so the person cannot switch.
- In view-only mode:
  - There is no caret and no editing control.
  - The keyboard, paste, cut and drop do not change the document.
  - A person can still select and copy text, follow links, and read comments and changes.
- On the shared server a viewer cannot change the document. This holds for a client that sends changes anyway, not only for the editor's own page.
- The toolbar keeps one height at a given width. Moving the caret into or out of a table does not add or remove controls.
- A control that cannot act where the caret is, or in the current mode, is disabled and says why. A refusal is shown without moving the page.
- Undo and redo have buttons. The page number and the page count are shown.
- Comments and tracked changes are shown as cards beside the page, each at the text it belongs to.
- Each person has one colour. It is the same on their caret, their comments and their changes, and it does not change when someone else comments or joins.
- From a phone's width to a wide window, no part of the page is out of reach. The page can be fitted to the window's width and zoomed.
- The demo shows the document's name, a list of samples, Open, Download, who is present, and a choice between editing alone and editing together.
- Opening the demo's address with nothing after it does not put the visitor in a shared room.
- The demo, with the editor inside it, looks as the canvas does, in the Mempipe design system's light theme and its dark theme.
- Everything the editor does today still works. `moon check --all` and `moon run demo:browser` pass, with the browser check changed only where it names a control that moved.

## Affected users and systems

- People who review or edit DOCX files in a browser, alone or together.
- People who only read a document, including on a phone.
- Hosts that build on `@mempipe/docxify-editor`. The demo is the only one today.
- The demo page and its collaboration server.

## Constraints

- The editor keeps behaving as Word does. This pipeline changes how the editor looks and what it offers on screen. It does not change what an edit does to the document.
- Do not implement the Mempipe design system in the editor package, and do not make the package depend on it. Only the demo uses its tokens.
- Accept and Reject on a change made in the current session, and hiding markup, are out of scope. The canvas shows them, and a later pipeline builds them.
- Do not show a control for something the engine cannot do. That rules out font, size, colour, alignment, find and replace, and inserting a table until the engine supports them.
- The demo keeps having no sign-in and no storage. A viewer is someone who opened a view-only address, not an account.
- Dependencies must be compatible with this repository's source-available license.
- Do not publish the package. Publishing is the operator's call.

## Open questions

None.
