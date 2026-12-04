// Reads the pixels of double cell borders in the browser demo, locally and in
// two shared tabs, and checks that each draws as two lines with a gap, as
// wide as Word draws it.
//
//   node scripts/check-browser.mjs border

import { check, same } from "./harness.mjs";

export const fixtures = ["generated/table-styles.docx", "generated/table-layout.docx"];

// Each fixture's double border: the edge crossed by a line down, just left
// of the words, from a word above it to a word below it. Each word is its
// text and which match of it on the first page to use. The border's width is
// in eighths of a point.
const doubles = {
  "generated/table-styles.docx": { above: ["R4C2", 3], below: ["R5C2", 3], eighths: 4 },
  "generated/table-layout.docx": { above: ["Header", 1], below: ["Own", 0], eighths: 12 },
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

export async function run(mode, a, b, fixture) {
  const { above, below, eighths } = doubles[fixture];
  for (const [who, tab] of b ? [["first", a], ["second", b]] : [["local", a]]) {
    await tab.front();
    // The toolbar covers the top of the window, so the edge is scrolled to
    // the middle. A screenshot's clip is in document coordinates.
    const r = await tab.ev(`(() => {
      scrollBy(0, textRect(${JSON.stringify(above)}).top - innerHeight / 2);
      const t = textRect(${JSON.stringify(above)}), u = textRect(${JSON.stringify(below)});
      const y = t.top + t.height / 2;
      return { x: Math.round(t.left) - 2 + scrollX, y: y + scrollY, height: u.top + u.height / 2 - y, dpr: devicePixelRatio };
    })()`);
    await tab.paint();
    const shot = await tab.send("Page.captureScreenshot", { format: "png", clip: { x: r.x, y: r.y, width: 1, height: r.height, scale: 1 } });
    const lines = runs(await tab.ev(`inkColumn(${JSON.stringify(shot.result.data)})`));
    // Word draws a double border as a line, a gap and a line, each as wide as
    // the border's stated width. Chrome draws a single border at least a CSS
    // pixel wide, and each part of a double gets the same.
    const part = Math.max(1, Math.round((eighths / 8) * (4 / 3))) * r.dpr;
    const label = `${mode}${b ? ` ${who}` : ""} a double border ${eighths} eighths wide`;
    check(`${label}: two lines with a gap`, lines.length === 3, lines);
    check(`${label}: as wide as Word's`, same(lines, [part, part, part]), { lines, part });
  }
}
