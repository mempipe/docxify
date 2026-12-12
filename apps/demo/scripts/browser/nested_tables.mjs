// Tables inside table cells, laid out as Word lays them out: where each
// level's text starts, the widths of their columns, merged cells, borders,
// and the height of a cell that holds a table.
//
//   node scripts/check-browser.mjs nested_tables

import { check } from "./harness.mjs";

export const fixture = "generated/nested-tables.docx";

export const helpers = `(() => {
  // Each line of the first page as its text, left edge of its text and top, in points.
  window.laidText = () => docxDemo.surface.pages[0].fragments.filter((f) => f.kind === "line").map((f) => {
    const first = f.line.pieces.find((p) => p.text.trim());
    return { text: f.line.pieces.map((p) => p.text).join("").trim(), x: first ? f.x + first.x : null, y: f.y };
  });
  // Each drawn cell of the first page, with the edges that have a border.
  window.laidCells = () => docxDemo.surface.pages[0].fragments.filter((f) => f.kind === "cell").map((f) => ({ x: f.x, y: f.y, width: f.width, height: f.height,
    borders: Object.entries(f.borders).filter(([, b]) => b && b.style !== "nil" && b.style !== "none").map(([side, b]) => side + ":" + b.style + ":" + b.size_eighths).sort() }));
})()`;

// Where Word's print of the fixture starts each line's text, in points from the page's left edge.
const WORD_X = {
  "Merged left": 77.76,
  Down: 233.28,
  Across: 278.4,
  Two: 278.4,
  Three: 323.28,
  "Merged right": 377.76,
  "Levels left": 77.76,
  "Level one": 227.76,
  "Level two": 233.28,
  "Deep A": 239.04,
  "Deep B": 288.96,
  "Levels right": 377.76,
};

const close = (a, b, within) => Math.abs(a - b) <= within;

export async function run(mode, a) {
  await a.paint();
  const lines = await a.ev(`laidText()`);
  const cells = await a.ev(`laidCells()`);
  const line = (text) => lines.find((l) => l.text === text);
  const around = (text) => {
    const l = line(text);
    return cells.filter((c) => c.x <= l.x && l.x < c.x + c.width && c.y <= l.y && l.y < c.y + c.height).sort((p, q) => q.width - p.width);
  };

  // Word's print gives each place to about half a point. A deeper level starts a little further right in Word, so the editor is up to 0.9pt left of Word at the third.
  for (const [text, x] of Object.entries(WORD_X)) {
    const l = line(text);
    check(`${mode} "${text}" starts where Word starts it`, !!l && close(l.x, x, 1), { laid: l, word: x });
  }

  // Each nested column is as wide as the grid says: 900, 1800 merged across two, 2600, and 1000 twips.
  const widths = (text) => around(text).at(-1)?.width;
  check(`${mode} nested columns follow their grids`,
    same([widths("Down"), widths("Across"), widths("Two"), widths("Three"), widths("Level two"), widths("Deep A"), widths("Deep B")], [45, 90, 45, 45, 130, 50, 50]),
    ["Down", "Across", "Two", "Three", "Level two", "Deep A", "Deep B"].map(widths));

  // The cell merged down is as tall as the two rows beside it, and the second row starts below the first.
  const down = around("Down").at(-1), across = around("Across").at(-1), two = around("Two").at(-1);
  check(`${mode} a cell merged down spans both nested rows`,
    down.y === across.y && two.y === across.y + across.height && close(down.height, across.height + two.height, 0.01), { down, across, two });

  // As in Word, the empty paragraph after each nested table takes no room, so the outer cell's bottom border follows the nested table's. Each is half a point wide, and a cell's edge is the middle of its border.
  const outer = around("Down")[0];
  check(`${mode} the cell holding the merged table ends at its foot`, close(outer.y + outer.height, two.y + two.height + 0.5, 0.01), { outer, two });
  const levels = around("Level one")[0], second = around("Level two").at(-1);
  check(`${mode} the cell holding three levels ends at the second level's foot`, close(levels.y + levels.height, second.y + second.height + 0.5, 0.01), { levels, second });

  // Every cell of every level has its table style's single half-point border on each side.
  const nested = cells.filter((c) => c.width < 150);
  check(`${mode} nested cells have single borders on each side`,
    nested.length === 7 && nested.every((c) => same(c.borders, ["bottom:single:4", "left:single:4", "right:single:4", "top:single:4"])), nested);
  const errors = a.errors;
  check(`${mode}: no exceptions`, errors.length === 0, errors);
}

const same = (x, y) => JSON.stringify(x) === JSON.stringify(y);
