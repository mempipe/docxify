// View-only in the browser demo, alone and in two shared tabs: nothing a
// viewer does changes the document, while selecting and copying still work
// and another person's edits still arrive.
//
//   node scripts/check-browser.mjs view

import { check } from "./harness.mjs";

export const windowSize = "1100,650";
export const fixture = "generated/simple-paragraphs.docx";

export const helpers = `(() => {
  window.texts = () => { const out = []; pm().state.doc.forEach((n) => out.push(n.textContent)); return out; };
  window.clip = (type, text) => { const dt = new DataTransfer(); if (text !== undefined) dt.setData("text/plain", text); pm().dom.dispatchEvent(new ClipboardEvent(type, { clipboardData: dt, bubbles: true, cancelable: true })); return dt.getData("text/plain"); };
  window.lineCenter = () => { const r = document.querySelector(".pages .line").getBoundingClientRect(); return [r.left + 40, r.top + r.height / 2]; };
})()`;

export async function run(mode, a, b) {
  // In a shared room the viewer is the second tab, so the first can edit.
  const viewer = b ?? a;
  await viewer.front(b ? a : undefined);
  const before = await viewer.ev(`texts()`);
  const exported = await viewer.digest();
  await viewer.ev(`docxDemo.surface.viewOnly = true`);

  const [x, y] = await viewer.ev(`lineCenter()`);
  for (const type of ["mousePressed", "mouseReleased"]) await viewer.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  await viewer.paint();
  check(`${mode} a click gives the view the keyboard, for copy`, await viewer.ev(`document.activeElement === pm().dom`));
  check(`${mode} a viewer has no caret`, await viewer.ev(`document.querySelectorAll(".pages .caret.local").length`) === 0);

  await viewer.send("Input.insertText", { text: "typed" });
  for (const type of ["keyDown", "keyUp"]) await viewer.send("Input.dispatchKeyEvent", { type, key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 });
  await viewer.ev(`select(start(0), start(0) + 5); clip("paste", "pasted"); clip("cut"); key("b", { metaKey: true }); key("z", { metaKey: true })`);
  await viewer.paint();
  const after = await viewer.ev(`texts()`);
  check(`${mode} typing, deleting, pasting, cutting and formatting change nothing`, JSON.stringify(after) === JSON.stringify(before), after);
  check(`${mode} the exported document is the same`, await viewer.digest() === exported);

  const copied = await viewer.ev(`select(start(0), start(0) + 5); clip("copy")`);
  check(`${mode} a viewer copies the selection`, copied === before[0].slice(0, 5), copied);

  if (b) {
    await a.front(b);
    await a.ev(`select(start(0), start(0))`);
    await a.send("Input.insertText", { text: "Hello " });
    await a.paint();
    await b.front(a);
    const seen = (await b.ev(`texts()`))[0];
    check(`${mode} a viewer sees another person's edit`, seen === "Hello " + before[0], seen);
  }

  await viewer.ev(`docxDemo.surface.viewOnly = false; select(start(1), start(1))`);
  await viewer.send("Input.insertText", { text: "again " });
  await viewer.paint();
  const edited = (await viewer.ev(`texts()`))[1];
  check(`${mode} leaving view-only edits again`, edited === "again " + before[1], edited);
}
