// The editor's own interface in the browser demo, alone and in two shared
// tabs: the toolbar keeps its height, a control that cannot act says why, a
// refusal does not move the page, and the modes, the page count, the buttons
// for undo and redo, and the demo's header show what they should.
//
//   node scripts/check-browser.mjs interface

import { check, waitForSharedCaret } from "./harness.mjs";

export const windowSize = "1440,900";
export const fixture = "generated/table.docx";

export const helpers = `(() => {
  window.texts = () => { const out = []; pm().state.doc.forEach((n) => out.push(n.textContent)); return out; };
  window.center = (selector) => { const r = $q(selector).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; };
  window.barHeight = () => document.querySelector(".docxify-toolbar").getBoundingClientRect().height;
  window.pageTop = () => document.querySelector(".pages .page").getBoundingClientRect().top;
  window.off = (name) => { const e = $id(name); return e.disabled || e.getAttribute("aria-disabled") === "true" || e.hasAttribute("data-disabled"); };
  window.why = (name) => { const e = $id(name); return document.getElementById(e.getAttribute("aria-describedby") ?? "")?.textContent ?? e.title ?? ""; };
})()`;

async function press(t, selector) {
  const [x, y] = await t.ev(`center(${JSON.stringify(selector)})`);
  for (const type of ["mousePressed", "mouseReleased"]) await t.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
}

export async function run(mode, a, b) {
  await a.front(b);
  const before = await a.ev(`texts()`);
  check(`${mode} the pages are styled without the host adding their rules`, await a.ev(`getComputedStyle(document.querySelector(".pages .page")).position === "relative" && !!document.querySelector(".docxify-editor > style")`));

  // The toolbar, with the caret out of a table and in one, wide and narrow.
  for (const width of [1440, 820]) {
    await a.send("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
    // A narrow window lays the demo's panel over the document, so it is closed to reach the page.
    if (width < 900) await a.ev(`document.querySelector(".demo-panel") && document.querySelector(".demo-icon").click()`);
    await a.ev(`select(start(0), start(0))`);
    await a.paint();
    const outside = await a.ev(`[barHeight(), off("table"), why("table")]`);
    await press(a, ".pages .cell");
    await a.paint();
    const inside = await a.ev(`[barHeight(), off("table")]`);
    check(`${mode} at ${width}px the Table menu is off outside a table, and says why`, outside[1] && outside[2].includes("table"), outside);
    check(`${mode} at ${width}px the Table menu can still take the keyboard, to say why`, await a.ev(`select(start(0), start(0)), !$id("table").disabled`));
    await press(a, ".pages .cell");
    await a.paint();
    check(`${mode} at ${width}px the Table menu is on in a cell`, !inside[1], inside);
    check(`${mode} at ${width}px the toolbar keeps its height`, outside[0] === inside[0] && outside[0] > 0, [outside[0], inside[0]]);
    // The mode switch is in the status bar, so each mode's toolbar is one height and a change of mode leaves the page where it was.
    // A long name is in the status bar's sentence while suggesting, and must not make the bar taller. A host's own button size must not make one mode's toolbar taller either.
    await a.ev(`author("Alexandra Montgomery-Fitzgerald"); document.head.append(Object.assign(document.createElement("style"), { id: "taller", textContent: ".docxify-toolbar .docxify-button,.docxify-select{height:38px}" }))`);
    const places = [];
    for (const next of ["edit", "suggest", "view"]) {
      await a.ev(`docxDemo.setMode("${next}")`);
      await a.paint();
      places.push(await a.ev(`[barHeight(), pageTop(), document.querySelector(".docxify-status").getBoundingClientRect().height]`));
    }
    const chosen = await a.ev(`docxDemo.setMode("suggest"), ["mode-suggest", "mode-edit"].map((name) => { const c = getComputedStyle($id(name)); return c.color + " " + c.boxShadow; })`);
    await a.ev(`docxDemo.setMode("edit"); document.getElementById("taller").remove()`);
    await a.paint();
    check(`${mode} at ${width}px the chosen mode looks different from the others`, chosen[0] !== chosen[1], chosen);
    check(`${mode} at ${width}px the mode switch is in the status bar`, await a.ev(`!!document.querySelector(".docxify-status [data-docxify='mode-view']") && !document.querySelector(".docxify-toolbar [data-docxify='mode-view']")`));
    check(`${mode} at ${width}px a change of mode does not move the page`, places.every(([bar, top, status]) => bar === places[0][0] && top === places[0][1] && status === places[0][2]), places);
  }
  // On a phone the tools do not fit. They stay one row that scrolls sideways, so the bar is the same height in every mode there too.
  await a.send("Emulation.setDeviceMetricsOverride", { width: 390, height: 844, deviceScaleFactor: 1, mobile: false });
  const narrow = [];
  for (const next of ["edit", "suggest", "view"]) {
    await a.ev(`docxDemo.setMode("${next}")`);
    await a.paint();
    narrow.push(await a.ev(`[barHeight(), pageTop()]`));
  }
  await a.ev(`docxDemo.setMode("edit")`);
  await a.paint();
  check(`${mode} at 390px a change of mode does not move the page`, narrow.every(([bar, top]) => bar === narrow[0][0] && top === narrow[0][1]), narrow);
  const reach = await a.ev(`(() => {
    const bar = document.querySelector(".docxify-toolbar");
    const hidden = bar.scrollWidth > bar.clientWidth;
    bar.scrollLeft = bar.scrollWidth;
    const last = $id("fields").getBoundingClientRect(), box = bar.getBoundingClientRect();
    const seen = last.left >= box.left && last.right <= box.right;
    bar.scrollLeft = 0;
    return [hidden, seen, document.documentElement.scrollWidth <= innerWidth];
  })()`);
  check(`${mode} at 390px the tools scroll sideways to the last one, and the page does not`, reach.every(Boolean), reach);
  // At a width where the last tool lies wholly past the edge, the row still shows that there is more, and a mouse wheel over it reaches the rest.
  await a.send("Emulation.setDeviceMetricsOverride", { width: 683, height: 844, deviceScaleFactor: 1, mobile: false });
  await a.paint();
  const cue = () => a.ev(`(() => { const bar = document.querySelector(".docxify-toolbar"); return [bar.hasAttribute("data-more-start"), bar.hasAttribute("data-more-end"), Math.round(bar.scrollLeft)]; })()`);
  const start = await cue();
  check(`${mode} at 683px the toolbar shows that tools lie past its end`, !start[0] && start[1], start);
  // The keyboard reaches a tool by focusing it. One that is only a sliver in view, under the fade, must come wholly into view.
  await a.ev(`$id("fields").focus()`);
  await a.paint();
  const focused = await a.ev(`(() => { const tool = $id("fields").getBoundingClientRect(), bar = document.querySelector(".docxify-toolbar").getBoundingClientRect(); return [Math.round(tool.left - bar.left), Math.round(bar.right - tool.right)]; })()`);
  check(`${mode} at 683px focusing the last tool brings it wholly into view`, focused[0] >= 0 && focused[1] >= 0, focused);
  await a.ev(`pm().focus(); document.querySelector(".docxify-toolbar").scrollLeft = 0`);
  await a.paint();
  // A host sets the toolbar's side inset in one place, and the row and its fades follow.
  await a.ev(`document.documentElement.style.setProperty("--docxify-toolbar-inset", "4px")`);
  const inset = await a.ev(`getComputedStyle(document.querySelector(".docxify-toolbar")).paddingLeft`);
  await a.ev(`document.documentElement.style.removeProperty("--docxify-toolbar-inset")`);
  check(`${mode} a host can set the toolbar's side inset`, inset === "4px", inset);
  const [wx, wy] = await a.ev(`center(".docxify-toolbar")`);
  await a.send("Input.dispatchMouseEvent", { type: "mouseWheel", x: wx, y: wy, deltaX: 0, deltaY: 400 });
  await a.wait("the row to scroll", `document.querySelector(".docxify-toolbar").scrollLeft > 0`).catch(() => {});
  await a.paint();
  const end = await cue();
  check(`${mode} at 683px a mouse wheel over the toolbar reaches the last tools`, end[2] > 0 && end[0] && !end[1] && await a.ev(`$id("fields").getBoundingClientRect().right <= innerWidth`), end);
  await a.ev(`document.querySelector(".docxify-toolbar").scrollLeft = 0`);
  await a.send("Emulation.clearDeviceMetricsOverride");
  await a.ev(`document.querySelector(".demo-panel") || document.querySelector(".demo-icon").click()`);
  await a.paint();

  // A control that cannot act is off, with the reason.
  await a.ev(`select(start(0), start(0))`);
  await a.paint();
  check(`${mode} Bold is off with nothing selected, and says why`, await a.ev(`off("bold") && why("bold") === "Select text first."`), await a.ev(`why("bold")`));
  await a.ev(`select(start(0), start(0) + 3)`);
  await a.paint();
  check(`${mode} Bold is on with text selected`, !(await a.ev(`off("bold")`)));
  await a.ev(`toggleTracking()`);
  await a.paint();
  const suggesting = await a.ev(`["bold", "bullet", "link", "picture", "style", "fields"].map((name) => off(name) && why(name).includes("Suggesting"))`);
  check(`${mode} while suggesting, what is not recorded is off, and says why`, suggesting.every(Boolean), suggesting);
  check(`${mode} while suggesting, Comment stays on`, !(await a.ev(`off("comment")`)));
  await a.ev(`toggleTracking()`);

  // A refusal is a toast over the page, and the page stays where it was.
  await a.ev(`select(start(0), start(0)); $id("notice").textContent = ""`);
  await a.paint();
  const top = await a.ev(`pageTop()`);
  await a.ev(`docxDemo.surface.table("row_below")`);
  await a.wait("the toast", `!!document.querySelector(".docxify-toast")`);
  await a.paint();
  check(`${mode} a refusal is shown as a toast`, await a.ev(`document.querySelector(".docxify-toast").textContent === $id("notice").textContent && $id("notice").textContent.length > 0`), await a.ev(`$id("notice").textContent`));
  check(`${mode} a refusal does not move the page`, (await a.ev(`pageTop()`)) === top, [top, await a.ev(`pageTop()`)]);

  // Undo and redo have buttons.
  await a.ev(`select(start(0), start(0))`);
  await a.send("Input.insertText", { text: "Q" });
  await a.paint();
  await press(a, "#undo");
  await a.paint();
  check(`${mode} the Undo button takes the typing back`, JSON.stringify(await a.ev(`texts()`)) === JSON.stringify(before), await a.ev(`texts()`));
  await press(a, "#redo");
  await a.paint();
  check(`${mode} the Redo button puts it back`, (await a.ev(`texts()`))[0] === "Q" + before[0], await a.ev(`texts()`));
  await press(a, "#undo");
  await a.paint();

  // A host can open the pages twice on one session and drop one, as React does in development. The session forgets the dropped one.
  await a.ev(`docxDemo.surface.constructor.open(docxDemo.session.replica, docxDemo.session, () => {}).then((extra) => extra.destroy())`);
  await a.ev(`select(start(0), start(0) + 3)`);
  await a.paint();
  await press(a, "#bullet");
  await a.paint();
  check(`${mode} a command still draws after another surface on the session was destroyed`, (await a.ev(`$id("bullet").getAttribute("aria-pressed")`)) === "true" && a.errors.length === 0, a.errors);
  await press(a, "#undo");
  await a.paint();

  // The status bar counts the pages the editor laid out.
  const status = await a.ev(`[document.querySelector(".docxify-status").textContent, docxDemo.surface.pages.length]`);
  check(`${mode} the status bar shows the page and the page count`, status[0].includes(`Page 1 of ${status[1]}`), status);

  // Viewing takes the editing controls away, and the switch brings them back.
  await a.ev(`docxDemo.setMode("view")`);
  await a.paint();
  check(`${mode} viewing shows no editing control, and a way back`, await a.ev(`!$id("bold") && !$id("undo") && !!$id("mode-edit") && document.querySelector(".docxify-badge").textContent.includes("View only")`));
  await press(a, "#mode-edit");
  await a.paint();
  check(`${mode} the mode switch returns to editing`, await a.ev(`!!$id("bold") && !docxDemo.session.viewOnly`));

  // The demo's header and samples.
  check(`${mode} the demo names the document and offers Open and Download`, await a.ev(`$id("name").textContent.length > 0 && !!$id("download") && !!$id("file")`), await a.ev(`$id("name").textContent`));
  check(`${mode} the demo lists the samples`, await a.ev(`[...document.querySelectorAll(".demo-panel a")].some((link) => link.getAttribute("href") === "?fixture=generated/comments.docx")`));

  if (!b) {
    // Sharing takes a moment. What is typed in that moment must not be accepted and then lost.
    await a.ev(`(() => {
      const real = window.fetch;
      window.fetch = (...args) => String(args[0]).startsWith("/share") ? new Promise((resolve) => { window.releaseShare = () => { window.fetch = real; resolve(real(...args)); }; }) : real(...args);
    })()`);
    await a.ev(`select(start(0), start(0))`);
    await a.paint();
    const kept = await a.ev(`texts()`);
    await press(a, "#share");
    await a.wait("the share request", `typeof window.releaseShare === "function"`);
    await a.send("Input.insertText", { text: "DURING " });
    await a.paint();
    check(`${mode} nothing is typed into a document while it is being shared`, JSON.stringify(await a.ev(`texts()`)) === JSON.stringify(kept), await a.ev(`texts()`));
    // The pages show that they take no edits, and nothing the person or the host does to the mode reopens them.
    check(`${mode} while it is being shared a document shows as view-only, with no mode switch`, await a.ev(`!$id("mode-suggest") && !$id("bold") && document.querySelector(".docxify-badge")?.textContent.includes("View only")`));
    await a.ev(`docxDemo.setMode("suggest"); author("Someone else")`);
    await a.ev(`pm().dom.focus()`);
    await a.send("Input.insertText", { text: "AFTER SWITCH " });
    await a.paint();
    check(`${mode} a change of mode or name does not reopen a document that is being shared`, JSON.stringify(await a.ev(`texts()`)) === JSON.stringify(kept), await a.ev(`texts()`));
    await a.ev(`docxDemo.setMode("edit")`);
    await a.ev(`releaseShare()`);
    await a.wait("the room", `location.search.includes("room=") && !$id("file").disabled && !!docxDemo.surface`);
    check(`${mode} the shared room holds the document as it was`, JSON.stringify(await a.ev(`texts()`)) === JSON.stringify(kept), await a.ev(`texts()`));
    check(`${mode} a shared document says its edits reach the room, and keeps its name`, await a.ev(`$id("note").textContent.includes("Shared") && $id("name").textContent === "table.docx"`), await a.ev(`[$id("note").textContent, $id("name").textContent]`));
    await a.ev(`select(start(0), start(0))`);
    await a.send("Input.insertText", { text: "after " });
    await a.paint();
    check(`${mode} the shared room takes edits again`, (await a.ev(`texts()`))[0] === "after " + kept[0], await a.ev(`texts()`));
    return;
  }

  // A person has one colour: on their caret in the other tab, and in the list of people.
  await a.ev(`author("Ada"); select(start(0) + 1, start(0) + 1)`);
  await waitForSharedCaret(a);
  await b.front(a);
  await b.wait("Ada's caret", `[...document.querySelectorAll(".pages .caret .name")].some((n) => n.textContent === "Ada")`);
  const colours = await b.ev(`(() => {
    const flag = [...document.querySelectorAll(".pages .caret .name")].find((n) => n.textContent === "Ada");
    const chip = [...document.querySelectorAll("#people .demo-person")].find((p) => p.title === "Ada");
    return [getComputedStyle(flag).backgroundColor, chip && getComputedStyle(chip).backgroundColor, document.querySelectorAll("#people .demo-person").length];
  })()`);
  check(`${mode} the demo lists who is here`, colours[2] === 2, colours);
  check(`${mode} a person's caret and their place in the list share a colour`, !!colours[0] && colours[0] === colours[1], colours);

  // The room's address without its key opens view-only, with no way to switch.
  const room = await b.ev(`new URLSearchParams(location.search).get("room")`);
  await b.send("Page.navigate", { url: await b.ev(`location.origin + location.pathname + "?room=${room}"`) });
  await b.wait("the viewer's pages", `!!window.docxDemo?.surface && document.querySelectorAll(".pages .line").length > 0`);
  check(`${mode} an address without the key opens view-only, locked`, await b.ev(
    `docxDemo.session.viewOnly && !document.querySelector('[data-docxify="mode-edit"]') && !document.querySelector('[data-docxify="bold"]') && document.querySelector(".docxify-badge").textContent.includes("View only")`));
  check(`${mode} a viewer's address does not carry the key`, !(await b.ev(`location.search`)).includes("key="));
  check(`${mode} a viewer sees the name the document was shared with`, (await b.ev(`document.getElementById("name").textContent`)) === "table.docx", await b.ev(`document.getElementById("name").textContent`));
  // The host cannot loosen what the server allows: asking for editing leaves a viewer viewing.
  await b.ev(`docxDemo.setMode("edit"); docxDemo.surface.viewOnly = false`);
  await b.paint();
  check(`${mode} a viewer's pages keep hiding Reply when something asks them to edit`, await b.ev(`document.querySelector(".pages").classList.contains("view-only")`));
  check(`${mode} a host that asks a viewer's editor to edit still gets view-only`, await b.ev(
    `docxDemo.session.viewOnly && docxDemo.surface.viewOnly && !document.querySelector('[data-docxify="bold"]') && !document.querySelector('[data-docxify="mode-edit"]')`));
}
