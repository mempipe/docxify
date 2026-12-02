// Arrows across hidden runs with real key presses, in a line, at a line wrap
// and at a paragraph's end, and checks where the caret stops and is painted.
// Word 16.109.1 for Mac stopped and drew the caret in the same places.
//
//   node scripts/check-browser.mjs hidden

import { check, same } from "./harness.mjs";

export const fixture = "generated/hidden-text.docx";

export const helpers = `(() => {
  window.hiddenRuns = () => {
    const out = [];
    pm().state.doc.firstChild.forEach((n, at) => {
      if (n.marks.some((m) => m.attrs.info?.effective?.hidden)) out.push([at + 1, at + 1 + n.nodeSize]);
    });
    return out;
  };
  window.caretY = (pos) => {
    if (pos !== undefined) select(pos, pos);
    return Math.round(docxDemo.surface.caretRect().top);
  };
  window.paintedY = () => {
    const caret = document.querySelector(".pages .caret.local");
    return caret && Math.round(caret.getBoundingClientRect().top);
  };
})()`;

async function press(t, key, modifiers = 0) {
  const vk = { ArrowLeft: 37, ArrowRight: 39, End: 35 }[key];
  for (const type of ["keyDown", "keyUp"]) await t.send("Input.dispatchKeyEvent", { type, key, code: key, windowsVirtualKeyCode: vk, modifiers });
  await t.paint();
  return t.ev(`[pm().state.selection.head, paintedY()]`);
}

export async function run(mode, a, b) {
  const runs = await a.ev("hiddenRuns()");
  // Each run follows a word of four characters, `wNN `, and the second
  // character of a word is on one line only.
  const lines = await a.ev(`hiddenRuns().map(([from, to]) => [caretY(from - 3), caretY(to + 1)])`);
  const wrap = lines.findIndex(([before, after], i) => i > 0 && after > before && lines.slice(0, i).some(([b, f]) => f > b));
  check(`${mode} the fixture wraps a second time at a hidden run`, wrap > 0, lines);
  const next = await a.ev("start(1)");
  const nextY = await a.ev(`caretY(${next + 1})`);
  const last = runs.length - 1;
  const cases = [
    ["in a line", 0],
    ["at a line wrap", wrap],
    ["at a paragraph's end", last],
  ];
  for (const [label, i] of cases) {
    const [from, to] = runs[i];
    const [above, below] = lines[i];
    const after = i === last ? [next, nextY] : [to + 1, below];
    const onward = i === last ? [next + 1, nextY] : [to + 2, below];
    // Word draws the caret before hidden text where the text after it is drawn.
    const want = [[from, i === last ? above : below], after, onward, after, [from, i === last ? above : below], [from - 1, above]];
    await a.ev(`select(${from - 1}, ${from - 1})`);
    const got = [];
    for (const key of ["ArrowRight", "ArrowRight", "ArrowRight", "ArrowLeft", "ArrowLeft", "ArrowLeft"]) got.push(await press(a, key));
    check(`${mode} ${label}: arrows stop before the hidden run and cross it in one press`, same(got.map(([head]) => head), want.map(([head]) => head)), { got, want });
    check(`${mode} ${label}: the caret is drawn where Word draws it`, same(got, want), { got, want });
  }
  const [first, end] = runs[0];
  await a.ev(`select(${first}, ${first})`);
  const heads = [];
  for (const key of ["ArrowRight", "ArrowLeft", "ArrowLeft"]) heads.push((await press(a, key, 8))[0]);
  const anchor = await a.ev("pm().state.selection.anchor");
  check(`${mode} Shift with the arrows extends the selection by the same stops`, anchor === first && same(heads, [end + 1, first, first - 1]), { anchor, heads });
  // End keeps the caret at its line's end, but only until the caret next moves.
  const [wrapFrom, wrapTo] = runs[wrap];
  await a.ev(`select(${wrapFrom - 3}, ${wrapFrom - 3})`);
  const moves = [];
  for (const key of ["End", "ArrowRight", "ArrowLeft"]) moves.push(await press(a, key));
  const afterEnd = [[wrapFrom, lines[wrap][0]], [wrapTo + 1, lines[wrap][1]], [wrapFrom, lines[wrap][1]]];
  check(`${mode} after End, the arrows draw the stop before a wrapped hidden run on the next line`, same(moves, afterEnd), { moves, afterEnd });
  // The person's own undo places the caret, so End's line end ends there.
  const firstWrap = lines.findIndex(([before, after]) => after > before);
  const [firstFrom] = runs[firstWrap];
  await a.ev(`select(${firstFrom}, ${firstFrom})`);
  await a.send("Input.insertText", { text: "Y" });
  await a.ev(`select(${wrapFrom - 2}, ${wrapFrom - 2})`);
  await press(a, "End");
  await a.ev('key("z", { metaKey: true })');
  await a.paint();
  const undone = await a.ev("[pm().state.selection.head, paintedY()]");
  check(`${mode} undo after End draws the restored stop before a wrapped hidden run on the next line`, same(undone, [firstFrom, lines[firstWrap][1]]), { undone, want: [firstFrom, lines[firstWrap][1]] });
  if (b) {
    // A peer's edit earlier in the story moves the caret but keeps End's line end.
    await a.ev(`select(${wrapFrom - 3}, ${wrapFrom - 3})`);
    await press(a, "End");
    await b.front(a);
    await b.ev("select(1, 1)");
    await b.send("Input.insertText", { text: "P" });
    await a.front(b);
    const kept = await a.ev("[pm().state.selection.head, paintedY()]");
    check(`${mode} a peer's edit before the caret keeps it at its line's end`, same(kept, [wrapFrom + 1, lines[wrap][0]]), kept);
    await b.front(a);
    await b.ev('key("z", { metaKey: true })');
    await a.front(b);
  }
  // A caret inside hidden text, such as a peer's, is drawn with the text after it.
  const [from] = runs[wrap];
  check(`${mode} a caret inside hidden text at a wrap is drawn on the next line`, await a.ev(`caretY(${from + 2})`) === lines[wrap][1]);
}
