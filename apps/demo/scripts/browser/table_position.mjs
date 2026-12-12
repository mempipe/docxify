// Where tables sit across the page, in a document marked for the current Word
// and in one that is not, which Word places by its older rule.
import { check } from "./harness.mjs";

export const fixtures = ["generated/table-position-unmarked.docx", "generated/table-position.docx"];

export const helpers = `(() => {
  window.textStarts = () => Object.fromEntries(docxDemo.surface.pages.flatMap((page) => page.fragments
    .filter((f) => f.kind === "line" && f.line.pieces.length)
    .map((f) => [f.line.pieces.map((p) => p.text).join("").trim(), f.x + f.line.pieces[0].x - page.margins.left])));
})()`;

// How far Word's print starts each cell's text from the page margin, in points: unmarked, then marked.
const WORD = {
  "Plain a1": [0.0, 5.3], "Plain a2": [100.1, 105.4], "Plain b1": [0.0, 5.3], "Plain b2": [100.1, 105.4],
  "Unset a1": [5.3, 8.4], "Unset a2": [105.4, 108.5], "Unset b1": [5.3, 8.4], "Unset b2": [105.4, 108.5],
  "Indent a1": [36.0, 44.4], "Indent a2": [136.1, 144.5], "Indent b1": [36.0, 44.4], "Indent b2": [136.1, 144.5],
  "Thick a1": [0.0, 6.0], "Thick a2": [100.1, 106.1], "Thick b1": [0.0, 6.0], "Thick b2": [100.1, 106.1],
  "First a1": [0.0, 23.0], "First a2": [85.4, 108.5], "First b1": [-14.6, 8.4], "First b2": [85.4, 108.5],
  "Centre a1": [139.4, 139.4], "Centre a2": [239.3, 239.3], "Centre b1": [139.4, 139.4], "Centre b2": [239.3, 239.3],
  "Right a1": [307.9, 285.1], "Right a2": [393.4, 370.3], "Right b1": [278.9, 270.5], "Right b2": [378.7, 370.3],
  "Skip a1": [100.1, 108.5], "Skip b1": [0.0, 8.4], "Skip b2": [100.1, 108.5],
  "Out a1": [0.0, 5.3], "Out a2": [250.1, 255.4], "Out b1": [0.0, 5.3], "Out b2": [250.1, 255.4],
  "In a1": [18.5, 23.8], "In a2": [63.4, 68.9], "In b1": [18.5, 23.8], "In b2": [63.4, 68.9],
  "No a1": [8.4, 13.7], "No a2": [53.3, 58.8], "No b1": [8.4, 13.7], "No b2": [53.3, 58.8],
  "End a1": [154.6, 157.0], "End a2": [199.7, 202.1], "End b1": [154.6, 157.0], "End b2": [199.7, 202.1],
};

export async function run(mode, a, b, fixture) {
  const starts = await a.ev("textStarts()");
  const current = fixtures.indexOf(fixture);
  for (const [text, places] of Object.entries(WORD)) {
    check(`${mode} ${current ? "marked" : "unmarked"} "${text}" starts where Word starts it`, Math.abs(starts[text] - places[current]) <= 0.5, { laid: starts[text], word: places[current] });
  }
  check(`${mode} no exceptions`, a.errors.length === 0, a.errors);
}
