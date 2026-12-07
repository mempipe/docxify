// While a document's fonts load, the editor says the document is loading and
// gives no page count, and the editing controls wait. Opening another file
// holds its fonts so the waiting state can be checked before pages appear.
//
//   node scripts/check-browser.mjs loading

import { fileURLToPath } from "node:url";
import { check } from "./harness.mjs";

export const fixture = "generated/simple-paragraphs.docx";

export const helpers = `(() => {
  // Keeps every font face from loading until the function it returns is called.
  window.holdFonts = () => { const load = FontFace.prototype.load; let go; const held = new Promise((r) => (go = r));
    FontFace.prototype.load = function () { return held.then(() => load.call(this)); };
    return () => { FontFace.prototype.load = load; go(); }; };
  window.shown = () => ({ loading: document.querySelector(".docxify-loading")?.textContent ?? null, pages: !!document.querySelector(".docxify-scroller .pages"),
    failed: document.querySelector(".docxify-failed")?.textContent ?? null,
    status: document.querySelector(".docxify-status").textContent,
    style: $id("style").textContent.trim(),
    tools: Object.fromEntries([...document.querySelectorAll(".docxify-toolbar [data-docxify]")].map(e => [e.dataset.docxify, {
      off: e.disabled || e.getAttribute("aria-disabled") === "true" || e.hasAttribute("data-disabled"),
      reason: document.getElementById(e.getAttribute("aria-describedby") ?? "")?.textContent ?? "",
    }])) });
})()`;

export async function run(mode, a) {
  // Opening a file replaces the shared room, so the wait is read once, alone.
  if (mode !== "local") return;
  const tools = ["undo", "redo", "style", "bold", "italic", "underline", "bullet", "number", "link", "comment", "picture", "table", "fields"];
  const unavailable = (state, reason) => tools.every(name => state.tools[name]?.off && state.tools[name].reason === reason);
  const restored = state => ["undo", "redo", "style", "bullet", "number", "link", "comment", "picture", "fields"].every(name => state.tools[name] && !state.tools[name].off)
    && !!state.style && state.status.includes("Double-click a header or footer");
  const noDocument = state => !state.style && !state.status.includes("Double-click a header or footer");
  const before = await a.ev(`shown()`);
  check("an open document shows its page count and no loading message", before.loading === null && before.pages && /Page 1 of \d/.test(before.status), before);

  // python-docx.docx sets text in Courier, a family the first document does not load.
  const file = fileURLToPath(new URL("../../fixtures/real-world/python-docx.docx", import.meta.url));
  const choose = async (path) => {
    await a.wait("the file picker to be available", `!$id("file").disabled`);
    const { root } = (await a.send("DOM.getDocument")).result;
    const { nodeId } = (await a.send("DOM.querySelector", { nodeId: root.nodeId, selector: "#file" })).result;
    await a.send("DOM.setFileInputFiles", { nodeId, files: [path] });
  };
  await a.ev(`$id("fields").click()`);
  await a.wait("Fields to open", `$id("fields").getAttribute("aria-expanded") === "true"`);
  await a.ev(`window.release = holdFonts(); void 0`);
  await choose(file);
  await a.wait("the first document's pages to go", `!document.querySelector(".docxify-scroller .pages")`);
  await a.paint();
  const waiting = await a.ev(`shown()`);
  check("while fonts load, the scroller says the document is loading", waiting.loading === "Loading document…" && !waiting.pages, waiting);
  check("while fonts load, the status bar gives no page count", !waiting.status.includes("Page"), waiting);
  check("while fonts load, the whole toolbar is unavailable and says why", unavailable(waiting, "The document is loading."), waiting.tools);
  check("while fonts load, no style or edit hint is shown", noDocument(waiting), waiting);
  await a.ev(`["style", "table"].forEach(name => $id(name).click())`);
  await a.paint();
  check("while fonts load, unavailable menus stay closed", await a.ev(`["style", "table", "fields"].every(name => $id(name).getAttribute("aria-expanded") !== "true")`));

  await a.ev(`release()`);
  await a.wait("the new document's pages", `!!document.querySelector(".docxify-scroller .pages .line")`);
  await a.paint();
  const after = await a.ev(`shown()`);
  check("once the pages appear, the loading message is gone and the page count is back", after.loading === null && /Page 1 of \d/.test(after.status), after);
  check("once the pages appear, controls return to their normal states", restored(after), after);
  check("the previous document’s Fields menu stays closed", await a.ev(`$id("fields").getAttribute("aria-expanded") !== "true"`));

  // A surface open can reject after the demo has accepted a valid DOCX.
  await a.ev(`(() => { const Surface = docxDemo.surface.constructor, open = Surface.open;
    Surface.open = async () => { Surface.open = open; throw new Error("test surface open failure"); };
  })()`);
  await choose(file);
  await a.wait("the surface open error", `!!document.querySelector(".docxify-failed")`);
  await a.paint();
  const failed = await a.ev(`shown()`);
  check("after a failed open, the whole toolbar is unavailable and says why", unavailable(failed, "The document could not be opened."), failed.tools);
  check("after a failed open, no style, page count or edit hint is shown", noDocument(failed) && !failed.status.includes("Page") && !failed.pages, failed);

  await a.ev(`$id("fields").click()`);
  await a.paint();
  check("after a failed open, Fields cannot open", await a.ev(`$id("fields").getAttribute("aria-expanded") !== "true"`));

  await choose(file);
  await a.wait("a document opens after the failure", `!!document.querySelector(".docxify-scroller .pages .line")`);
  await a.paint();
  const recovered = await a.ev(`shown()`);
  check("after recovery, styles, controls and hints are restored", recovered.failed === null && restored(recovered), recovered);
  const errors = a.errors;
  check("no exceptions", errors.length === 0, errors);
}
