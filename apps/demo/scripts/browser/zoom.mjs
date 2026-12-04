// Zoom and a narrow window in the browser demo: no part of the page is out
// of reach, and a click lands on the text under it at any zoom.
//
//   node scripts/check-browser.mjs zoom

import { check } from "./harness.mjs";

export const windowSize = "820,700";
export const fixture = "generated/simple-paragraphs.docx";

export const helpers = `(() => {
  window.lineBox = () => { const r = document.querySelector(".pages .line>span").getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; };
  window.caretBox = () => { const r = docxDemo.surface.caretRect(); return r && [r.left, r.top, r.height]; };
  window.pageLeft = () => { const box = scroller(); box.scrollLeft = 0; return document.querySelector(".pages .page").getBoundingClientRect().left - box.getBoundingClientRect().left; };
})()`;

export async function run(mode, a, b) {
  await a.front(b);
  check(`${mode} a narrow window can reach the page's left edge`, await a.ev(`pageLeft()`) >= 0, await a.ev(`pageLeft()`));

  const pageWidth = () => a.ev(`document.querySelector(".pages .page").getBoundingClientRect().width`);
  // A narrow window opens fitted to its width, so the full size is measured at 100%.
  await a.ev(`docxDemo.surface.zoom = 1`);
  await a.paint();
  const full = await pageWidth();
  for (const zoom of [1, 1.5, 0.5]) {
    await a.ev(`docxDemo.surface.zoom = ${zoom}`);
    await a.paint();
    const drawn = await pageWidth();
    check(`${mode} at ${zoom * 100}% the page is drawn that much larger`, Math.abs(drawn - full * zoom) < 1, { drawn, full });
    const [left, top, width, height] = await a.ev(`lineBox()`);
    const x = left + width / 2;
    const y = top + height / 2;
    for (const type of ["mousePressed", "mouseReleased"]) await a.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    await a.paint();
    const caret = await a.ev(`caretBox()`);
    // A caret goes to the nearer edge of the letter clicked, so it is within a letter of the click.
    const near = caret && Math.abs(caret[0] - x) <= 8 * zoom && caret[1] <= y && y <= caret[1] + caret[2];
    check(`${mode} at ${zoom * 100}% a click places the caret under it`, near, { x, y, caret });
    check(`${mode} at ${zoom * 100}% the page's left edge is still in reach`, await a.ev(`pageLeft()`) >= 0);
  }
  await a.ev(`docxDemo.surface.zoom = 1`);
}
