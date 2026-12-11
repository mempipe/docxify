// The padding of fixed-width cells, measured from their visible text and cell edges.
import { check } from "./harness.mjs";

export const fixture = "generated/table-cell-margins.docx";

export const helpers = `(() => {
  window.cellMargins = (label) => {
    const spans = [...document.querySelectorAll(".pages .line > span")];
    const left = spans.find(span => span.textContent === label + "L")?.getBoundingClientRect();
    const right = spans.find(span => span.textContent === label + "R")?.getBoundingClientRect();
    if (!left || !right) return null;
    const cell = [...document.querySelectorAll(".pages .cell")].map(e => e.getBoundingClientRect())
      .find(rect => rect.top <= left.top + left.height / 2 && rect.bottom >= right.top + right.height / 2);
    if (!cell) return null;
    const pixelsPerPoint = cell.width / 150;
    return [(left.left - cell.left) / pixelsPerPoint, (cell.right - right.right) / pixelsPerPoint];
  };
})()`;

export async function run(mode, a, b) {
  await a.front(b);
  const expected = {
    Implicit: [8, 12], Bare: [0, 0], Based: [8, 12], Part: [9, 0], PartBased: [9, 12],
    Missing: [8, 12], Direct: [4, 6], Zero: [0, 3], Builtin: [5.4, 5.4],
    BuiltinChild: [9, 5.4], Broken: [0, 0], IdOnly: [0, 0],
    NilTable: [0, 12], NilCell: [8, 12], NilStyle: [0, 12],
    NoWidthCell: [0, 12], AutoTable: [0, 12],
  };
  for (const [label, margins] of Object.entries(expected)) {
    const drawn = await a.ev(`cellMargins(${JSON.stringify(label)})`);
    check(`${mode} ${label} cell draws its resolved side margins`,
      drawn?.every((value, i) => Math.abs(value - margins[i]) < 0.75), { drawn, margins });
  }
  check(`${mode} no exceptions`, a.errors.length === 0, a.errors);
}
