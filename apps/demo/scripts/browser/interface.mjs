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
    check(`${mode} at ${width}px the Table menu is on in a cell`, !inside[1], inside);
    check(`${mode} at ${width}px the toolbar keeps its height`, outside[0] === inside[0] && outside[0] > 0, [outside[0], inside[0]]);
  }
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

  if (!b) return;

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
}
