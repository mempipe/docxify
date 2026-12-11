// The room a table's borders take: where the text of cells with wide borders
// starts and ends, how far apart their rows are, and where a table with wide
// borders breaks across pages.
import { check } from "./harness.mjs";

export const fixture = "generated/table-border-room.docx";

export const helpers = `(() => {
  // Each page's lines, with the gap from the text to the middle of the cell border it is aligned to.
  window.borderRoom = () => docxDemo.surface.pages.map((page) => {
    const cells = page.fragments.filter((f) => f.kind === "cell");
    return page.fragments.filter((f) => f.kind === "line" && f.line.pieces.length).map((f) => {
      const text = f.line.pieces.map((p) => p.text).join("").trim();
      const left = f.x + f.line.pieces[0].x, right = f.x + Math.max(...f.line.pieces.map((p) => p.x + p.width));
      const baseline = f.y + f.line.ascent;
      const cell = cells.filter((c) => c.x <= left && right <= c.x + c.width && c.y <= baseline && baseline <= c.y + c.height).sort((a, b) => a.width - b.width)[0];
      return { text, baseline, gap: !cell ? null : text.endsWith("R") ? cell.x + cell.width - right : left - cell.x };
    });
  });
})()`;

// Where Word's print puts each line: the gap from its text to the middle of the cell border beside it, and
// how far its baseline is below that of the line above its table. In points.
const WORD = {
  "ZeroL": [3.0, 19.9], "ZeroR": [2.9, 34.1], "Zero below": [null, 54.0],
  "TwoL": [3.0, 22.1], "TwoR": [2.9, 36.0], "Two below": [null, 58.1],
  "TenL": [10.0, 30.0], "TenR": [10.0, 44.2], "Ten below": [null, 74.2],
  "Shared a1L": [1.9, 16.6], "Shared a1R": [2.0, 30.5], "Shared a2L": [3.0, 16.6], "Shared a2R": [0.9, 30.5], "Shared b1L": [1.9, 54.5], "Shared b1R": [2.0, 68.4], "Shared b2L": [3.0, 54.5], "Shared b2R": [0.9, 68.4], "Shared below": [null, 85.0],
  "Mixed a1L": [0.0, 19.9], "Mixed a1R": [0.0, 33.8], "Mixed a2L": [0.1, 19.9], "Mixed a2R": [0.1, 33.8], "Mixed b1L": [0.0, 54.0], "Mixed b1R": [0.0, 67.9], "Mixed b2L": [0.1, 54.0], "Mixed b2R": [0.1, 67.9], "Mixed below": [null, 87.8],
  "Double a1L": [2.4, 18.5], "Double a1R": [2.1, 32.4], "Double a2L": [2.2, 18.5], "Double a2R": [2.4, 32.4], "Double b1L": [2.4, 50.9], "Double b1R": [2.1, 64.8], "Double b2L": [2.2, 50.9], "Double b2R": [2.4, 64.8], "Double below": [null, 83.3],
  "Foot a1L": [0.0, 13.9], "Foot a1R": [0.1, 27.8], "Foot a2L": [0.1, 13.9], "Foot a2R": [0.2, 27.8], "Foot a3L": [0.1, 13.9], "Foot a3R": [0.0, 55.9], "Foot below": [null, 79.9],
  "Exact a1L": [3.0, 19.9], "Exact a1R": [2.8, 34.1], "Exact a2L": [3.2, 19.9], "Exact a2R": [2.8, 34.1], "Exact b1L": [3.0, 70.1], "Exact b1R": [2.8, 84.0], "Exact b2L": [3.2, 70.1], "Exact b2R": [2.8, 84.0], "Exact below": [null, 120.0],
  "Least a1L": [3.0, 20.2], "Least a1R": [2.8, 34.1], "Least a2L": [3.2, 20.2], "Least a2R": [2.8, 34.1], "Least b1L": [3.0, 76.1], "Least b1R": [2.8, 90.0], "Least b2L": [3.2, 76.1], "Least b2R": [2.8, 90.0], "Least below": [null, 132.0],
  "UnevenL": [4.1, 13.9], "UnevenR": [3.4, 27.8], "Uneven below": [null, 42.0],
  "NestedL": [3.0, 25.9], "NestedR": [2.9, 40.1], "Nested below": [null, 66.0],
  "Stand a1L": [0.0, 26.2], "Stand a1R": [0.1, 40.1], "Stand a2L": [0.1, 42.0], "Stand a2R": [0.1, 56.2], "Stand a3L": [0.1, 58.1], "Stand a3R": [0.0, 72.0], "Stand b1L": [0.0, 94.1], "Stand b1R": [0.1, 108.0], "Stand b2L": [0.1, 110.2], "Stand b2R": [0.1, 124.1], "Stand b3L": [0.1, 126.0], "Stand b3R": [0.0, 140.2], "Stand below": [null, 154.1],
};

const close = (a, b) => Math.abs(a - b) <= 0.5;

export async function run(mode, a) {
  await a.paint();
  const pages = await a.ev("borderRoom()");
  const lines = pages.flat();
  for (const [text, [gap, below]] of Object.entries(WORD)) {
    const line = lines.find((l) => l.text === text);
    const above = lines.find((l) => l.text === `${text.split(/ |[LR]$/)[0]} above`);
    const laid = line && above && [line.gap, line.baseline - above.baseline];
    check(`${mode} "${text}" is where Word puts it`, !!laid && (gap === null || close(laid[0], gap)) && close(laid[1], below), { laid, word: [gap, below] });
  }

  // Word fits 32 rows on the table's first page, with a whole border above the first and below the last, and repeats the header on the next.
  const rows = pages.slice(2).map((page) => page.filter((l) => l.text.startsWith("Row ")).map((l) => Number(l.text.slice(4))));
  const upTo = (from, to) => Array.from({ length: to - from }, (_, i) => from + i);
  check(`${mode} a table with wide borders breaks where Word breaks it`, JSON.stringify(rows) === JSON.stringify([upTo(0, 32), [0, ...upTo(32, 40)]]), rows);
  check(`${mode} no exceptions`, a.errors.length === 0, a.errors);
}
