// The room a table's borders take: where the text of cells with wide borders
// starts and ends, how far apart their rows are, and where a table with wide
// borders, and one inside a cell, breaks across pages, and the borders there.
import { check, same } from "./harness.mjs";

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
  // The lines drawn above a cell's text, as the pixels of each line and the gaps between them in turn.
  window.linesAbove = (text) => {
    const at = [...document.querySelectorAll(".pages .line")].find((l) => l.textContent.trim() === text).getBoundingClientRect();
    const ink = [...document.querySelectorAll(".pages .edge")].flatMap((edge) => {
      const r = edge.getBoundingClientRect(), css = getComputedStyle(edge);
      const top = parseFloat(css.borderTopWidth), bottom = parseFloat(css.borderBottomWidth);
      const over = r.left < at.left && at.left < r.right && r.width > r.height && r.bottom <= at.top + 1 && r.top > at.top - 25;
      return over ? [[r.top, top], [r.bottom - bottom, bottom]].filter(([, width]) => width) : [];
    }).sort((a, b) => a[0] - b[0]);
    return ink.flatMap(([y, width], i) => (i ? [y - ink[i - 1][0] - ink[i - 1][1], width] : [width])).map(Math.round);
  };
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
  "One a1L": [0.0, 13.9], "One a1R": [3.0, 28.1], "One a2L": [0.1, 13.9], "One a2R": [2.9, 28.1], "One below": [null, 42.0],
  "Over a1L": [0.0, 14.2], "Over a1R": [0.0, 28.1], "Over a2L": [0.1, 14.2], "Over a2R": [0.1, 28.1], "Over b1L": [0.0, 52.1], "Over b1R": [0.0, 66.0], "Over b2L": [0.1, 52.1], "Over b2R": [0.1, 66.0], "Over below": [null, 80.2],
  "Under a1L": [0.0, 13.9], "Under a1R": [0.0, 28.1], "Under a2L": [0.1, 13.9], "Under a2R": [0.1, 28.1], "Under b1L": [0.0, 61.9], "Under b1R": [0.0, 76.1], "Under b2L": [0.1, 61.9], "Under b2R": [0.1, 76.1], "Under below": [null, 90.0],
  "Level a1L": [0.0, 24.0], "Level a1R": [0.0, 38.2], "Level a2L": [0.1, 24.0], "Level a2R": [0.1, 38.2], "Level b1L": [0.0, 62.2], "Level b1R": [0.0, 76.1], "Level b2L": [0.1, 62.2], "Level b2R": [0.1, 76.1], "Level c1L": [0.0, 110.2], "Level c1R": [0.0, 124.1], "Level c2L": [0.1, 110.2], "Level c2R": [0.1, 124.1], "Level below": [null, 138.0],
  "Triple a1L": [2.5, 19.0], "Triple a1R": [2.5, 32.9], "Triple a2L": [2.6, 19.0], "Triple a2R": [2.4, 32.9], "Triple b1L": [2.5, 51.8], "Triple b1R": [2.5, 66.0], "Triple b2L": [2.6, 51.8], "Triple b2R": [2.4, 66.0], "Triple below": [null, 85.0],
  "Lines a1L": [6.0, 26.2], "Lines a1R": [3.0, 40.1], "Lines a2L": [3.0, 26.2], "Lines a2R": [6.0, 40.1], "Lines b1L": [6.0, 60.0], "Lines b1R": [3.0, 74.2], "Lines b2L": [3.0, 60.0], "Lines b2R": [6.0, 74.2], "Lines below": [null, 100.1],
  "Rank a1L": [0.0, 13.9], "Rank a1R": [0.0, 28.1], "Rank a2L": [0.1, 13.9], "Rank a2R": [0.1, 28.1], "Rank b1L": [0.0, 48.0], "Rank b1R": [0.0, 61.9], "Rank b2L": [0.1, 48.0], "Rank b2R": [0.1, 61.9], "Rank below": [null, 76.1],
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
    check(`${mode} "${text}" is where Word puts it`, !!laid && (gap === null ? laid[0] === null : laid[0] !== null && close(laid[0], gap)) && close(laid[1], below), { laid, word: [gap, below] });
  }

  // Word fits 32 rows on the table's first page, with a whole border above the first and below the last, and repeats the header on the next.
  const rows = (name, ...on) => on.map((i) => pages[i].filter((l) => l.text.startsWith(`${name} `)).map((l) => Number(l.text.split(" ")[1])));
  const upTo = (from, to) => Array.from({ length: to - from }, (_, i) => from + i);
  const broken = rows("Row", 2, 3);
  check(`${mode} a table with wide borders breaks where Word breaks it`, same(broken, [upTo(0, 32), [0, ...upTo(32, 40)]]), broken);
  const held = rows("Held", 5, 6);
  check(`${mode} a nested table with wide borders breaks where Word breaks it`, same(held, [upTo(0, 31), upTo(31, 40)]), held);
  // Five of this row's eight lines fit on the first page.
  const deep = rows("Deep", 11, 12);
  check(`${mode} a row two tables deep splits where Word splits it`, same(deep, [upTo(0, 37), upTo(37, 64)]), deep);
  const kept = rows("Kept", 13, 14);
  check(`${mode} a header row goes to the next page with the first row below it, as in Word`, same(kept, [[], upTo(0, 4)]), kept);

  // Where a page cuts a table, Word draws the table's outside border, 6 points here, in place of the thin one between
  // rows. Below a repeated header it draws the header's own, 3 points, in the thin one's room. Each entry is a page's
  // rows, how far its second and last baselines are below its first, and its table's first and last borders.
  const cut = await a.ev(`docxDemo.surface.pages.slice(7, 11).map((page) => {
    const cells = page.fragments.filter((f) => f.kind === "cell").sort((a, b) => a.y - b.y);
    return [cells[0].borders.top, cells.at(-1).borders.bottom].map((b) => b.size_eighths / 8);
  })`);
  for (const [i, [name, rows, second, last]] of [
    ["Frame", upTo(0, 43), 17.0, 611.5],
    ["Frame", [0, ...upTo(43, 50)], 14.4, 101.5],
    ["Part", upTo(0, 45), 13.9, 619.0],
    ["Part", upTo(45, 56), 13.9, 140.4],
  ].entries()) {
    const on = pages[7 + i].filter((l) => l.text.startsWith(`${name} `));
    const laid = [1, on.length - 1].map((k) => on[k].baseline - on[0].baseline);
    const drawn = on.map((l) => Number(l.text.split(" ")[1]));
    check(`${mode} page ${8 + i} holds the rows Word puts on it`, same(drawn, rows), drawn);
    check(`${mode} page ${8 + i} has its rows where Word puts them`, close(laid[0], second) && close(laid[1], last), { laid, word: [second, last] });
    check(`${mode} page ${8 + i} has the table's outside border above and below its rows`, same(cut[i], [6, 6]), cut[i]);
  }

  // Word draws a triple border as five equal parts, and this style as a line, then a gap and a line half as wide. The page rounds each to whole pixels.
  await a.ev(`document.querySelectorAll(".pages .page")[4].scrollIntoView()`);
  await a.wait("the page of border styles", `[...document.querySelectorAll(".pages .line")].some((l) => l.textContent.trim() === "Lines a1L")`);
  for (const [text, parts] of [["Triple a1L", [1, 1, 1, 1, 1]], ["Lines a1L", [8, 4, 4]]]) {
    const drawn = await a.ev(`linesAbove(${JSON.stringify(text)})`);
    check(`${mode} the border above "${text}" has the lines Word draws`, same(drawn, parts), drawn);
  }
  check(`${mode} no exceptions`, a.errors.length === 0, a.errors);
}
