// Reads the pixels of double cell borders in the browser demo, locally and in
// two shared tabs, and checks that each draws as a line, a gap and a line of
// equal widths, each the stated width rounded to whole pixels.
//
//   node scripts/check-browser.mjs border

import { check, same } from "./harness.mjs";

export const fixtures = ["generated/table-styles.docx", "generated/table-layout.docx", "generated/double-borders.docx"];

// Each fixture's double borders: the edge crossed by a line down, just right
// of the words, from a word above it to a word below it. Each word is its
// text and which match of it on the first page to use. A border's width is
// in eighths of a point.
const doubles = {
  "generated/table-styles.docx": [{ above: ["R4C2", 3], below: ["R5C2", 3], eighths: 4 }],
  "generated/table-layout.docx": [{ above: ["Header", 1], below: ["Own", 0], eighths: 12 }],
  "generated/double-borders.docx": [
    { above: ["Above", 0], below: ["Four", 0], eighths: 4 },
    { above: ["Four", 0], below: ["Eight", 0], eighths: 8 },
    { above: ["Eight", 0], below: ["Eleven", 0], eighths: 11 },
    { above: ["Eleven", 0], below: ["Sixteen", 0], eighths: 16 },
  ],
};

export const helpers = `(() => {
  window.textRect = ([text, nth]) => [...document.querySelector(".pages .page").querySelectorAll(".line span")]
    .filter((s) => s.textContent === text)[nth].getBoundingClientRect();
  // The rows of a one-pixel column of a PNG, as "ink" where red outweighs
  // green and blue, which the borders checked here are and their fills are not.
  window.inkColumn = async (png) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height);
    const g = canvas.getContext("2d");
    g.drawImage(image, 0, 0);
    const d = g.getImageData(0, 0, 1, image.height).data;
    const out = [];
    for (let i = 0; i < d.length; i += 4) out.push(d[i] - Math.max(d[i + 1], d[i + 2]) > 40);
    return out;
  };
})()`;

/** The lengths in device pixels of alternating ink and gap runs, from the first ink to the last. */
const runs = (column) => {
  const first = column.indexOf(true);
  const last = column.lastIndexOf(true);
  if (first < 0) return [];
  const out = [];
  for (let i = first; i <= last; i++) {
    if (i === first || column[i] !== column[i - 1]) out.push(0);
    out[out.length - 1]++;
  }
  return out;
};

/** The runs of ink and gap across the edge between two words. */
async function measure(tab, { above, below }) {
  // The toolbar covers the top of the window, so the edge is scrolled to
  // the middle. A screenshot's clip is in document coordinates.
  const r = await tab.ev(`(() => {
    scrollBy(0, textRect(${JSON.stringify(above)}).top - innerHeight / 2);
    const t = textRect(${JSON.stringify(above)}), u = textRect(${JSON.stringify(below)});
    const y = t.top + t.height / 2;
    return { x: Math.ceil(Math.max(t.right, u.right)) + 2 + scrollX, y: y + scrollY, height: u.top + u.height / 2 - y, dpr: devicePixelRatio };
  })()`);
  await tab.paint();
  const shot = await tab.send("Page.captureScreenshot", { format: "png", clip: { x: r.x, y: r.y, width: 1, height: r.height, scale: 1 } });
  return { lines: runs(await tab.ev(`inkColumn(${JSON.stringify(shot.result.data)})`)), dpr: r.dpr };
}

export async function run(mode, a, b, fixture) {
  for (const [who, tab] of b ? [["first", a], ["second", b]] : [["local", a]]) {
    await tab.front();
    // A host page may reset every box to border-box, which must not close the gap.
    for (const reset of mode === "local" ? [false, true] : [false]) {
      if (reset) await tab.ev(`document.head.append(Object.assign(document.createElement("style"), { textContent: "*, *::before, *::after { box-sizing: border-box; }" }))`);
      for (const edge of doubles[fixture]) {
        const { lines, dpr } = await measure(tab, edge);
        // Word draws a line, a gap and a line, each as wide as the border's
        // stated width. Each part here is that width in whole CSS pixels, at
        // least one, so that two lines and a gap always show.
        const part = Math.max(1, Math.round((edge.eighths / 8) * (4 / 3))) * dpr;
        const label = `${mode}${b ? ` ${who}` : ""}${reset ? " under a border-box reset" : ""} a double border ${edge.eighths} eighths wide`;
        check(`${label}: two lines with a gap`, lines.length === 3, lines);
        check(`${label}: equal parts of the stated width in whole pixels`, same(lines, [part, part, part]), { lines, part });
      }
    }
  }
}
