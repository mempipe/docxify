// Arrows across hidden runs with real key presses, in a line, at a line wrap
// and at a paragraph's end, and checks where the caret stops and is painted.
// Word 16.109.1 for Mac stopped and drew the caret in the same places.
// Then types, deletes and clicks beside hidden runs, as Word does: Delete and
// Backspace leave hidden text alone, and typed text stays visible.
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
  window.hiddenText = (text) => {
    let out = null;
    pm().state.doc.descendants((n, at) => {
      if (n.isText && n.text === text && n.marks.some((m) => m.attrs.info?.effective?.hidden)) out = [at, at + n.nodeSize];
    });
    return out;
  };
  // Hidden characters in the view, and in the export outside tracked deletions.
  window.hiddenCount = () => {
    let view = 0;
    pm().state.doc.descendants((n) => { if (n.isText && n.marks.some((m) => m.attrs.info?.effective?.hidden)) view += n.text.length; });
    const re = docxDemo.engine.open(docxDemo.session.replica.export());
    let exported = 0;
    const walk = (n, hidden, deleted) => {
      if (n.type === "run") hidden = !!n.effective?.hidden;
      if (n.type === "deletion" || n.deletion) deleted = true;
      if (n.type === "text" && hidden && !deleted) exported += [...n.text].length;
      n.children?.forEach((c) => walk(c, hidden, deleted));
    };
    re.inspect().stories.forEach((s) => walk(s, false, false));
    re.free();
    return { view, exported };
  };
  // The document's text, with "¶" between paragraphs and "↵" for a break.
  window.flat = () => pm().state.doc.textBetween(0, pm().state.doc.content.size, "¶", "↵");
  window.controlRun = () => {
    let out = null;
    pm().state.doc.descendants((n, at, parent) => {
      if (parent.type.name === "inline_control" && n.marks.some((m) => m.attrs.info?.effective?.hidden)) out = [at, at + n.nodeSize];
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
  // Where a click a little left or right of the caret at \`pos\` would land.
  window.caretPoint = (pos, dx) => {
    select(pos, pos);
    const r = docxDemo.surface.caretRect();
    return [r.left + dx, r.top + r.height / 2];
  };
  // Whether typed \`Q\` is hidden in the view and in the export, and whether it is painted.
  window.typed = () => {
    let view = null;
    pm().state.doc.descendants((n) => { if (n.isText && n.text.includes("Q")) view = n.marks.some((m) => !!m.attrs.info?.effective?.hidden); });
    const painted = [...document.querySelectorAll(".pages .line span")].some((s) => s.children.length === 0 && s.textContent.includes("Q"));
    const re = docxDemo.engine.open(docxDemo.session.replica.export());
    let exported = null;
    const walk = (n, hidden) => {
      if (n.type === "run") hidden = !!n.effective?.hidden;
      if (n.type === "text" && n.text.includes("Q")) exported = hidden;
      n.children?.forEach((c) => walk(c, hidden));
    };
    re.inspect().stories.forEach((s) => walk(s, false));
    re.free();
    return { view, painted, exported };
  };
  // Whether each line break in the export is hidden.
  window.breaksHidden = () => {
    const re = docxDemo.engine.open(docxDemo.session.replica.export());
    const out = [];
    const walk = (n, hidden) => {
      if (n.type === "run") hidden = !!n.effective?.hidden;
      if (n.type === "break" && !n.break_type) out.push(hidden);
      n.children?.forEach((c) => walk(c, hidden));
    };
    re.inspect().stories.forEach((s) => walk(s, false));
    re.free();
    return out;
  };
  window.toggleTracking = () => document.getElementById("track").click();
})()`;

async function press(t, key, modifiers = 0) {
  const vk = { ArrowLeft: 37, ArrowRight: 39, ArrowUp: 38, ArrowDown: 40, End: 35, Home: 36, Backspace: 8, Delete: 46, Enter: 13 }[key];
  // Headless Chrome on a Mac edits only for the commands a key event names.
  const commands = { Backspace: ["deleteBackward"], Delete: ["deleteForward"] }[key];
  for (const type of ["keyDown", "keyUp"]) await t.send("Input.dispatchKeyEvent", { type, key, code: key, windowsVirtualKeyCode: vk, modifiers, ...(type === "keyDown" && commands ? { commands } : {}) });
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
  await edits(mode, a, b, runs, wrap);
}

async function edits(mode, a, b, runs, wrap) {
  const original = await a.digest();
  const where = [["in a line", runs[0]], ["at a line wrap", runs[wrap]], ["in a text control", await a.ev("controlRun()")]];
  for (const tracking of ["", "tracked "]) {
    if (tracking) await a.ev("toggleTracking()");
    for (const [label, [from, to]] of where) {
      for (const [key, at] of [["Delete", from], ["Backspace", to]]) {
        await a.ev(`select(${at}, ${at})`);
        const [head] = await press(a, key);
        check(`${mode} ${tracking}${key} beside a hidden run ${label} changes nothing`, (await a.digest()) === original && head === at, head);
      }
    }
    // The keys still delete the visible character on the other side.
    const [, to] = runs[0];
    await a.ev(`select(${to}, ${to})`);
    await press(a, "Delete");
    check(`${mode} ${tracking}Delete after a hidden run deletes the next character`, (await a.digest()) !== original);
    await a.ev('key("z", { metaKey: true })');
    await a.paint();
    check(`${mode} ${tracking}undo restores that character`, (await a.digest()) === original);
  }
  await a.ev("toggleTracking()");

  const typesVisible = async (label, reach) => {
    const head = await reach();
    await a.send("Input.insertText", { text: "Q" });
    await a.paint();
    const want = { view: false, painted: true, exported: false };
    const got = await a.ev("typed()");
    check(`${mode} ${label}: typed text is visible in the view, on the page and in the export`, same(got, want), { head, got });
    if (b) {
      await b.front(a);
      check(`${mode} ${label}: the other tab shows it too`, same(await b.ev("typed()"), want), await b.ev("typed()"));
      await a.front(b);
    }
    await a.ev('key("z", { metaKey: true })');
    await a.paint();
    check(`${mode} ${label}: undo restores the document`, (await a.digest()) === original);
    return head;
  };
  const clickAt = async ([x, y]) => {
    for (const type of ["mousePressed", "mouseReleased"]) await a.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    await a.paint();
    return a.ev("pm().state.selection.head");
  };
  for (const [label, [from, to]] of where.slice(0, 2)) {
    await typesVisible(`after a hidden run ${label}`, () => a.ev(`(select(${to}, ${to}), ${to})`));
    const heads = [];
    for (const dx of [-2, 2]) {
      const point = await a.ev(`caretPoint(${to}, ${dx})`);
      heads.push(await typesVisible(`a click ${dx < 0 ? "left" : "right"} of a hidden run ${label}`, () => clickAt(point)));
    }
    // A click right of the run puts the caret just after it, where typed text took the run's hidden property.
    check(`${mode} clicks beside a hidden run ${label} land on either side of it, the right one just after it`, heads[1] === to && heads.every((h) => h === from || h === to || h === from - 1), heads);
  }
  const [, controlTo] = where[2][1];
  await typesVisible("after a hidden run in a text control", () => a.ev(`(select(${controlTo}, ${controlTo}), ${controlTo})`));
  const [, wrapTo] = runs[wrap];
  const [wrapFrom] = runs[wrap];
  const lands = [];
  lands.push(await typesVisible("Home on a line that a hidden run starts", async () => {
    await a.ev(`select(${wrapTo + 2}, ${wrapTo + 2})`);
    return (await press(a, "Home"))[0];
  }));
  lands.push(await typesVisible("Down into a line that a hidden run starts", async () => {
    await a.ev(`select(${wrapFrom - 3}, ${wrapFrom - 3})`);
    await press(a, "Home");
    return (await press(a, "ArrowDown"))[0];
  }));
  lands.push(await typesVisible("Up into a line that a hidden run starts", async () => {
    await a.ev(`select(${wrapTo + 2}, ${wrapTo + 2})`);
    await press(a, "Home");
    await press(a, "ArrowDown");
    return (await press(a, "ArrowUp"))[0];
  }));
  check(`${mode} Home, Down and Up put the caret before the hidden run that starts the line, as Word does`, lands.every((h) => h === wrapFrom), lands);
  await typesVisible("ArrowLeft back to a hidden run", async () => {
    const [, to] = runs[0];
    await a.ev(`select(${to + 1}, ${to + 1})`);
    return (await press(a, "ArrowLeft"))[0];
  });
  const lead = await a.ev("start(2)");
  await typesVisible("a paragraph's start, before hidden text", () => a.ev(`(select(${lead}, ${lead}), ${lead})`));

  // Shift+Enter after a hidden run inserts a visible break, so the caret and the text after it move down a line.
  {
    const [, to] = runs[0];
    const breaks = await a.ev("breaksHidden()");
    const line = await a.ev(`caretY(${to})`);
    const [head, painted] = await press(a, "Enter", 8);
    const after = await a.ev("breaksHidden()");
    const shown = (list) => list.filter((hidden) => !hidden).length;
    check(`${mode} Shift+Enter after a hidden run moves the text after it to a new line`, head === to + 1 && painted > line, { head, painted, line });
    check(`${mode} Shift+Enter after a hidden run exports a visible break`, after.length === breaks.length + 1 && shown(after) === shown(breaks) + 1, { breaks, after });
    if (b) {
      await b.front(a);
      check(`${mode} Shift+Enter after a hidden run: the other tab exports it too`, same(await b.ev("breaksHidden()"), await a.ev("breaksHidden()")));
      await a.front(b);
    }
    await a.ev('key("z", { metaKey: true })');
    await a.paint();
    check(`${mode} Shift+Enter after a hidden run: undo restores the document`, (await a.digest()) === original);
  }

  await a.ev("toggleTracking()");
  const [, to] = runs[0];
  await typesVisible("tracked, after a hidden run", () => a.ev(`(select(${to}, ${to}), ${to})`));
  // Backspace removes the author's own tracked typing outright; the hidden text after it was never selected.
  const [from] = runs[0];
  await a.ev(`select(${from}, ${from})`);
  await a.send("Input.insertText", { text: "Q" });
  await a.paint();
  const [cancelled] = await press(a, "Backspace");
  await press(a, "Backspace");
  check(`${mode} tracked Backspace over typing before a hidden run leaves the caret there, and Backspace again deletes`, cancelled === from && (await a.digest()) !== original, { cancelled, from });
  await a.ev('key("z", { metaKey: true })');
  await a.paint();
  check(`${mode} tracked undo restores it`, (await a.digest()) === original);
  await a.ev("toggleTracking()");

  // Word puts the caret before hidden text that opens a line, so Backspace
  // there deletes what ends the line above: a space, a break or a paragraph mark.
  const [hidFrom, hidTo] = await a.ev(`hiddenText("HID")`);
  const [, leadTo] = await a.ev(`hiddenText("LEAD")`);
  const opens = [
    ["a wrapped line", wrapTo + 2, wrapFrom, wrapTo, " "],
    ["a line after a break", hidTo + 3, hidFrom, hidTo, "↵"],
    ["a paragraph", lead + 8, lead, leadTo, "¶"],
  ];
  // What one deletion took from `before`, or null when `after` is not `before` less one stretch.
  const removed = (before, after) => {
    const cut = before.length - after.length;
    let i = 0;
    while (i < after.length && before[i] === after[i]) i++;
    return before.slice(i + cut) === after.slice(i) ? before.slice(i, i + cut) : null;
  };
  for (const tracking of ["", "tracked "]) {
    if (tracking) await a.ev("toggleTracking()");
    for (const [label, from, before, end, ending] of opens) {
      await a.ev(`select(${from}, ${from})`);
      await a.paint();
      const line = await a.ev("paintedY()");
      const [head, y] = await press(a, "Home");
      check(`${mode} ${tracking}Home on ${label} that hidden text opens puts the caret before it, drawn on that line`, head === before && y === line, { head, before, y, line });
      const text = await a.ev("flat()");
      await press(a, "Backspace");
      // A tracked deletion stays in the view, so only the export shows it.
      const gone = tracking ? null : removed(text, await a.ev("flat()"));
      const changed = (await a.digest()) !== original;
      check(`${mode} ${tracking}Backspace there deletes what ends the line above`, changed && (tracking || gone === ending), { changed, gone, ending });
      await a.ev('key("z", { metaKey: true })');
      await a.paint();
      check(`${mode} ${tracking}undo restores it`, (await a.digest()) === original);

      // Word keeps hidden text at the start of a selection it deletes or types over.
      const hidden = await a.ev("hiddenCount()");
      for (const [action, run] of [["Backspace", () => press(a, "Backspace")], ["typing", () => a.send("Input.insertText", { text: "x" })]]) {
        await a.ev(`select(${from}, ${from})`);
        await press(a, "Home", 8);
        await run();
        await a.paint();
        const kept = await a.ev("hiddenCount()");
        const want = action === "typing" ? { view: hidden.view + 1, exported: hidden.exported + 1 } : hidden;
        check(`${mode} ${tracking}Shift+Home on ${label} that hidden text opens, then ${action}, keeps the hidden text`, same(kept, want) && (await a.digest()) !== original, { kept, want });
        if (action === "Backspace") {
          // Word leaves the caret after the kept hidden text, where Backspace does nothing.
          const deleted = await a.digest();
          const caret = await a.ev("pm().state.selection.head");
          const [head] = await press(a, "Backspace");
          check(`${mode} ${tracking}the caret stays after the kept hidden text, and Backspace again changes nothing`, caret === end && head === end && (await a.digest()) === deleted, { caret, head, end });
        }
        await a.ev('key("z", { metaKey: true })');
        await a.paint();
        check(`${mode} ${tracking}undo restores it`, (await a.digest()) === original);
      }
    }
    if (tracking) await a.ev("toggleTracking()");
  }
}
