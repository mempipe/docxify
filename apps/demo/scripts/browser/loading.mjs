// While a document's fonts load, the editor says the document is loading and
// gives no page count. Opening another file holds its fonts, so the wait can
// be read before the pages appear.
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
    status: document.querySelector(".docxify-status").textContent });
})()`;

export async function run(mode, a) {
  // Opening a file replaces the shared room, so the wait is read once, alone.
  if (mode !== "local") return;
  const before = await a.ev(`shown()`);
  check("an open document shows its page count and no loading message", before.loading === null && before.pages && /Page 1 of \d/.test(before.status), before);

  // python-docx.docx sets text in Courier, a family the first document does not load.
  const file = fileURLToPath(new URL("../../fixtures/real-world/python-docx.docx", import.meta.url));
  const { root } = (await a.send("DOM.getDocument")).result;
  const { nodeId } = (await a.send("DOM.querySelector", { nodeId: root.nodeId, selector: "#file" })).result;
  await a.ev(`window.release = holdFonts(); void 0`);
  await a.send("DOM.setFileInputFiles", { nodeId, files: [file] });
  await a.wait("the first document's pages to go", `!document.querySelector(".docxify-scroller .pages")`);
  await a.paint();
  const waiting = await a.ev(`shown()`);
  check("while fonts load, the scroller says the document is loading", waiting.loading === "Loading document…" && !waiting.pages, waiting);
  check("while fonts load, the status bar gives no page count", !waiting.status.includes("Page"), waiting);

  await a.ev(`release()`);
  await a.wait("the new document's pages", `!!document.querySelector(".docxify-scroller .pages .line")`);
  await a.paint();
  const after = await a.ev(`shown()`);
  check("once the pages appear, the loading message is gone and the page count is back", after.loading === null && /Page 1 of \d/.test(after.status), after);
  const errors = a.errors;
  check("no exceptions", errors.length === 0, errors);
}
