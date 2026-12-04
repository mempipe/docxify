# Editor and demo redesign: decisions

D1 to D4 are the operator's, given on 2026-12-04. D5 to D12 are the builder's, and the operator approved them the same day. D13 and D14 came from the build, and the operator approved them on 2026-12-05. D15 and D16 are the operator's, given on 2026-12-05.

No other pipeline has a binding decision. 00004 D1 says tracked changes and comments are drawn as Word draws them, with balloons beside the page. D8 keeps that.

### D1 — View-only is both a host setting and a server role

The operator's answer was "both". The host tells the editor to open view-only, and can lock it there. The shared server also refuses a viewer's changes, so a client that sends changes anyway changes nothing.

### D2 — The interface is a React library in the editor package, on Base UI, with no Mempipe styling

Binding: any later pipeline that adds interface to `@mempipe/docxify-editor`.

The operator said: "this should be under editor package", "use base ui", "do not implement mempipe design system in editor package", "allow styling from consumer", and on approval, "use base ui with react library editor is react library now".

So:

- The toolbar, the popups, the toast and the status bar are React components in the package, built on Base UI.
- The package ships no Mempipe token, font or component, and does not depend on the Mempipe design system.
- A host restyles the interface from outside the package. D7 says how.
- The demo supplies the Mempipe look.

A later pipeline is in violation if it adds a Mempipe token value, a Mempipe font or a dependency on the Mempipe design system to the package, or adds a control whose look a host cannot change through D7's contract.

What would overturn this: the operator deciding the editor is a Mempipe-only product, with no host that wants another look.

### D3 — The demo has a light and a dark theme

The operator said "yes support dark theme". The canvas shows light only. The dark theme uses the Mempipe design system's dark token values with the same layout.

The page itself stays as the document states it in both themes. A document's white paper and black text are the document's, not the interface's.

### D4 — Accept, Reject and hiding markup are a later pipeline

The canvas shows Accept and Reject on every change, and a Hide markup control. The operator put both in "later one". This pipeline draws neither control. The condition that brings them back is the operator opening that pipeline.

### D5 — A view-only session refuses every change at one place

Every edit already reaches the document through `Session.apply`, and undo and redo through `Session.undo` and `Session.redo`. A view-only session refuses all three. Nothing else needs to know the mode for the document to stay unchanged, whatever key, paste, drop or button fires.

On top of that, view-only draws no caret and the interface shows no editing control. Selecting, copying, following links and reading balloons do not go through `apply`, so they keep working.

Rejected: making each input path check the mode. There are many paths (keys, IME, paste, cut, drop, buttons, form fields), and one missed path would change the document.

### D6 — A shared room is made on request and has an edit key

Today a room's name is its base's path, so anyone who knows a fixture's name can edit its room. There is no way to tell an editor from a viewer.

The server will make a room when someone asks to share:

- The request names a sample or carries an uploaded file. The answer is a random room name and a random edit key.
- The editing address carries the room and the key. The view-only address carries the room only.
- A connection that presents the room's key may write. Any other connection is read-only, which Hocuspocus enforces on the server (`MessageReceiver.ts` drops a read-only connection's updates).
- The editor's "Copy link" gives the view-only address by default, with a second choice for the editing address.

This also meets "opening the demo's address with nothing after it does not put the visitor in a shared room": the root opens the page alone, and sharing is a choice.

What it costs:

- Opening the same sample with `?collab` in two browsers no longer joins one room. The second person needs the address the first one copied.
- After a server restart every room is gone, as an uploaded file's room is today. A sample's room can no longer be restored from a tab that reconnects. The tab still holds the document, and Download keeps it.
- `demo:collab` and the shared half of `demo:browser` must be changed to ask for a room first.

Rejected: keeping rooms named by path and adding a `?mode=view` flag. A viewer could remove the flag, which fails D1.

### D7 — A host styles the interface through stable names and CSS variables

- Each part has a stable class name, such as `docxify-toolbar` and `docxify-button`. Base UI's state attributes, such as `data-disabled` and `data-pressed`, are left on the elements.
- Colours, type, radius and spacing come from CSS custom properties named `--docxify-*`.
- The package ships one small stylesheet with layout and neutral defaults for those properties, so a host that styles nothing still gets a usable editor.
- The demo sets the properties from the Mempipe token values, for light and for dark, and adds what the properties cannot express.
- Icons come from `lucide-react` (ISC). A host changes an icon's size and colour through CSS.

Rejected: a `className` prop or a slot for every part. That is more surface than one host needs. Add it when a host cannot reach a part through the names above.

### D8 — Balloons stay drawn by the page, restyled as cards

The layout already places each balloon at its text, draws its connector and its move arrow, and paginates it. The cards on the canvas are those balloons with a border, a radius, an author mark and a time. So the painter keeps drawing them, with class names and `--docxify-*` properties a host can style.

Rejected: drawing the cards in React beside the pages. It would need a second placement of every balloon, kept in step with the layout.

Consequence for a phone: the canvas shows comments and changes listed under the page. This pipeline does not build that list. On a narrow window, Fit width fits the page and its balloons together, and zoom reaches the text. The list is deferred until the operator asks for it, because it is a second way to show the same items.

### D9 — A person's colour comes from their name

Today the page gives authors colours in the order they first appear in the document, so a new comment can shift everyone's colour. A person's caret colour is a separate random pick.

One function will map a name to a colour from one palette. The balloons, the shading of commented text, the carets and the people list all use it. A colour then depends on nothing but the name.

What it costs:

- Two people can get the same colour. With a palette of eight, that is likely once four or more are present. Their names still tell them apart.
- Authors no longer get the colours Word would give them in order. The intent asks for stable colours, which Word's order cannot give.
- A host can pass its own palette.

### D10 — Zoom scales the laid-out pages

The layout is in points and does not depend on the window. Zoom scales the drawn pages and leaves the layout alone, so line breaks and page breaks never change with zoom. Fit width is the zoom at which the page and its balloons span the window.

The page is cut off at 820px today because `.pages` centres its content inside a box that scrolls sideways. Centring will only apply when the content fits.

To check during the build: clicking, selecting and the popups read positions from the drawn pages. Each must be correct at a zoom other than 100%.

### D11 — The toolbar's controls are always present, and say why when they cannot act

- Table commands sit in one Table menu. Outside a table the menu is disabled.
- While suggesting, the controls the editor refuses are disabled: formatting, styles, lists, links, pictures, tables, fields and form fields.
- With nothing selected, Bold, Italic and Underline are disabled, because the editor cannot yet format the text typed next.
- A disabled control's reason is its tooltip, and is also its accessible description.
- A refusal that still happens, such as typing inside a field result, is a toast over the page.

The editor's own refusals stay. The disabled states are a second, earlier signal, not a replacement.

### D12 — The demo copies the Mempipe token values

The demo's stylesheet states the Mempipe design system's light and dark token values, from `@mempipe/design-system` 0.2.0, and loads Geist and Geist Mono from Fontsource (OFL-1.1). The demo does not depend on the design system's package, so the repository builds without access to it.

What it costs: the values are a copy and can drift. The stylesheet names the version they came from.

### D13 — Where the build departs from the canvas

- **No list-level buttons.** The canvas shows two. The editor changes a list item's level only with the caret at the item's start or with several paragraphs selected, as Tab does. A button would do nothing at most caret positions, with no way to say why. Tab and Shift+Tab still work.
- **Cards show a name, not a picture or a time.** A balloon's text is laid out by the page's own layout, as D8 keeps it. A picture and a time would be new items in that layout.
- **Fields is a menu.** The canvas shows one Update fields button. The demo had two side by side, an action and a switch, and the audit found them confusing. The menu holds both: "Update fields now" and "Ask Word to update fields on open".
- **Two links to copy.** The canvas shows one Copy link. The header has "Copy view link" for everyone in a room and "Copy edit link" for those who hold its key, so nobody shares the key by mistake.
- **No "Hide markup".** D4 moved it out.
- **On a phone, Fit width fits the page and its balloons together,** as D8 says. On a 390px window that draws the page at about 30%, so reading means zooming in.

### D14 — While a file loads, the page shows it loading

Before, the demo kept the open document on screen until the next one was ready, and Download during that time gave the old file. The editor now belongs to one session: when the host passes another, the old pages go and the new ones are drawn when their fonts are loaded.

So the page switches at once. The header names the new file, Open stays off until its pages are drawn, and Download gives the file the header names. A file that cannot be opened at all leaves the open document in place and says why.

Rejected: drawing the next document in a hidden second editor and swapping when it is ready. That is a second editor on the page to save a moment of blank pages.

### D15 — The mode switch is in the status bar

The canvas shows the switch at the right of the toolbar. That made the toolbars unequal. At 820px the editing toolbar wrapped to two rows with the switch alone on the second, and the viewing bar stayed one row, so a change of mode moved the page 38px. Sharing passes through Viewing, so pressing Shared moved it too.

On 2026-12-05 the operator said: "move the mode switch into the status bar".

- The switch sits in the status bar, before Fit width and zoom.
- The sentence about suggesting moves there too, in place of the hint about headers and footers.
- The editing toolbar and the viewing bar are one height, so a change of mode leaves the page where it was.

That holds down to the width where the editing tools themselves no longer fit on one row, about 750px. On a 390px window they take three rows and the viewing bar takes one, so a change of mode still moves the page there. Making the tools one row that scrolls sideways would close that. It is a different choice, and was not taken.

### D16 — The toolbar is one row that scrolls sideways

D15 left the editing tools wrapping where they do not fit. On a 390px window they took three rows and the viewing bar one, so a change of mode still moved the page there.

On 2026-12-05 the operator said: "make the toolbar one row that scrolls sideways on phone".

- The toolbar never wraps. Where the tools fit, nothing changes.
- Where they do not fit, as on a phone, the row scrolls sideways. It shows no scrollbar, because one would add to the bar's height on some systems.
- The bar is then one height in every mode at every width, so a change of mode leaves the page where it was on a phone too.

What it costs: where the tools do not fit, the later ones are out of sight until the row is scrolled. An end with tools out of sight fades, so the row never looks complete when it is not. A touch scrolls it, and so does a mouse wheel over it.

## Dependencies added

| Package | License | Where |
| --- | --- | --- |
| `react`, `react-dom` | MIT | the editor package, as peer dependencies; the demo |
| `@base-ui/react` | MIT | the editor package |
| `lucide-react` | ISC | the editor package |
| `@fontsource-variable/geist`, `@fontsource-variable/geist-mono` | OFL-1.1 | the demo |

Each is pinned to an exact version at least two weeks old when it is added.
