// Adds and removes table rows and columns with the table buttons in the
// browser demo, locally and in two shared tabs, and checks the view, the
// engine, the painted page, the other tab, the export and undo.
//
//   node prototypes/docx-engine/scripts/check-browser.mjs table

import { check, choose, same, waitForSharedCaret } from "./harness.mjs";

const tableFirst = "real-world/opc-RP009-Deleted-Table-Row.docx";
export const fixtures = ["generated/table.docx", tableFirst];

export const helpers = `(() => {
  window.texts = () => { const out = []; pm().state.doc.forEach((n) => out.push(n.type.name === "paragraph" ? n.textContent : "[" + n.type.name + "]")); return out; };
  // Each link of the view, as its text and where it points, in document order.
  window.links = () => { const out = []; pm().state.doc.descendants((n) => { if (!n.isText) return true;
    const m = n.marks.find((m) => m.type.name === "link"); if (!m) { out.last = null; return; }
    if (out.last === m.attrs.id) out[out.length - 1][0] += n.text; else out.push([n.text, m.attrs.target]); out.last = m.attrs.id; }); return out.map((x) => x); };
  // The same from the engine's inspection.
  window.engineLinks = () => { const out = []; const text = (n) => (n.type === "text" ? n.text : "") + (n.children ?? []).map(text).join("");
    const walk = (n) => { if (n.type === "hyperlink") out.push([text(n), n.anchor !== undefined ? (n.target ?? "") + "#" + n.anchor : n.target]); n.children?.forEach(walk); };
    pm().state.doc.forEach((p) => p.attrs.id && walk(docxDemo.session.inspectNode(p.attrs.id))); return out; };
  // The painted spans holding a word, with their colour and whether they are underlined.
  window.look = (word) => [...document.querySelectorAll(".pages .line span")].filter((s) => s.children.length === 0 && s.textContent.includes(word))
    .map((s) => getComputedStyle(s).color + (getComputedStyle(s).textDecorationLine.includes("underline") ? " u" : ""));
  window.bar = () => { const $ = (id) => $id(id); const form = !!$("linkform"), view = !!$("linkview");
    return { shown: form || view, form, view, text: $("linkopen")?.textContent ?? "",
      href: $("linkopen")?.getAttribute("href") ?? null, value: $("linkurl")?.value ?? "", focus: focusName() }; };
  window.below = () => { const c = docxDemo.surface.caretRect(); const b = ($id("linkform") ?? $id("linkview")).getBoundingClientRect();
    return !!c && b.top >= c.bottom && b.left >= 0 && b.right <= innerWidth; };
  window.pressedLink = () => $id("link").getAttribute("aria-pressed");
  window.firstTable = () => { let t = null; pm().state.doc.descendants((n) => { if (!t && n.type.name === "table") { t = n; return false; } return !t; }); return t; };
  // Each row of the first table as its drawn cells' text; a cell a vertical merge continues is not drawn.
  window.grid = () => { const t = firstTable(); if (!t) return null; const rows = []; t.forEach((r) => { const cells = []; r.forEach((c) => cells.push(c.textContent)); rows.push(cells); }); return rows; };
  window.engineGrid = () => { const t = firstTable(); if (!t) return null; const node = docxDemo.session.inspectNode(t.attrs.id);
    const text = (n) => (n.type === "text" ? n.text : "") + (n.children ?? []).map(text).join("");
    return node.children.filter((r) => r.type === "row").map((r) => r.children.filter((c) => c.type === "cell" && c.vertical_merge !== "continue").map(text)); };
  // Inside the first paragraph of drawn cell c of row r of the first table.
  window.cellPos = (r, c) => { let pos = null; pm().state.doc.descendants((n, p) => { if (pos !== null) return false; if (n.type.name !== "table") return true;
    let rp = p + 1; for (let i = 0; i < r; i++) rp += n.child(i).nodeSize; const row = n.child(r); let cp = rp + 1; for (let j = 0; j < c; j++) cp += row.child(j).nodeSize; pos = cp + 2; return false; }); return pos; };
  window.paintedCaret = (selector) => {
    const caret = document.querySelector(selector);
    if (!caret) return null;
    return [[...document.querySelectorAll(".pages .page")].indexOf(caret.closest(".page")), caret.style.left, caret.style.top];
  };
  window.tablebar = () => !$id("table").hasAttribute("data-disabled");
  // The drawn cells around the line "Inner A", in the table nested in a cell, as their heights; and the tops of that line and of the line "Last cell", which shares its row.
  window.nested = () => { const fragments = docxDemo.surface.pages[0].fragments;
    const line = (text) => fragments.find((f) => f.kind === "line" && f.line.pieces.map((p) => p.text).join("").trim() === text);
    const inner = line("Inner A"), last = line("Last cell");
    const around = fragments.filter((f) => f.kind === "cell" && f.x <= inner.x && inner.x < f.x + f.width && f.y <= inner.y && inner.y < f.y + f.height);
    return { heights: around.map((f) => f.height), inner: inner.y, last: last.y }; };
  window.widths = () => { const t = firstTable(); return t ? docxDemo.session.inspectNode(t.attrs.id).grid : null; };
  window.opened = []; window.open = (url, name, features) => { opened.push([url, name, features]); return null; };
  window.exported = () => { return docxDemo.engine.validate(docxDemo.session.replica.export()).valid; };
})()`;

const ORIGINAL = [["Name", "Role", "Notes"], ["Ada", "Spans two columns"], ["Inner AInner B", "Last cell"]];
const ROW = [["Name", "Role", "Notes"], ["Ada", "Spans two columns"], [""], ["Inner AInner B", "Last cell"]];
const TYPED = [["Name", "Role", "Notes"], ["Ada", "Spans two columns"], ["Typed"], ["Inner AInner B", "Last cell"]];
const COLUMN = [["Name", "", "Role", "Notes"], ["Ada", "", "Spans two columns"], ["", "Typed"], ["", "Inner AInner B", "Last cell"]];
const ABOVE = [["", "", ""], ...TYPED];
// Right of "Spans two columns", then left of the cell that adds after it.
const SPAN_RIGHT = [["Name", "Role", "Notes", ""], ["Ada", "Spans two columns", ""], ["Typed", ""], ["Inner AInner B", "Last cell", ""]];
const SPAN_LEFT = [["Name", "Role", "Notes", "", ""], ["Ada", "Spans two columns", "", ""], ["Typed", "", ""], ["Inner AInner B", "Last cell", "", ""]];
// Left of "Last cell", whose row starts with a cell a merge continues: grid column 2, inside the span of the cell below Ada.
const LEFT = [["Name", "Role", "", "Notes"], ["Ada", "Spans two columns"], ["Typed"], ["Inner AInner B", "", "Last cell"]];

export async function run(mode, a, b, fixture) {
  await a.front(b);
  if (fixture === tableFirst) {
    const original = await a.digest();
    await a.ev('pm().focus(); key("a", { metaKey: true })');
    await a.send("Input.imeSetComposition", { text: "に", selectionStart: 1, selectionEnd: 1 });
    await a.send("Input.insertText", { text: "日本" });
    await a.paint();
    check(`${mode} composing over the whole table is refused and leaves it visible`,
      await a.ev('!!document.querySelector(".pages .cell") && !pm().composing && !!$id("notice").textContent') &&
      await a.digest() === original);
    if (b) {
      await b.front(a);
      await b.ev("select(cellPos(0, 0), cellPos(0, 0))");
      await b.send("Input.insertText", { text: "Peer" });
      await a.front(b);
      check("shared peer typing appears after the refused composition", await a.ev('firstTable()?.textContent.includes("Peer")'));
    }
    return;
  }
  const settle = a.paint;
  const notice = () => a.ev(`$id("notice").textContent`);
  const clearNotice = () => a.ev(`$id("notice").textContent = ""`);
  const type = (text) => a.send("Input.insertText", { text });
  // The table commands are in the Table menu, opened and pressed as a person does.
  const press = (id) => choose(a, "#table", id);
  const click = press;
  const caret = async (r, c) => { const at = await a.ev(`cellPos(${r}, ${c})`); await a.ev(`select(${at}, ${at})`); await settle(); };
  const expect = async (label, want) => {
    await settle();
    const view = await a.ev(`grid()`), engine = await a.ev(`engineGrid()`);
    check(`${mode} ${label}: view`, same(view, want), { view, want });
    check(`${mode} ${label}: engine`, same(engine, want), { engine, want });
    if (b) {
      await b.front(a);
      const other = await b.ev(`grid()`);
      check(`${mode} ${label}: other tab`, same(other, want), other);
      await a.front(b);
    }
  };
  const original = await a.ev(`texts()`);
  await expect("opened", ORIGINAL);
  // As in Word, the empty paragraph after the nested table takes no room, so its row is one line tall.
  const nested = await a.ev(`nested()`);
  check(`${mode} opened: the cell holding a nested table is as tall as that table's cell`,
    nested.heights.length === 2 && Math.abs(nested.heights[0] - nested.heights[1]) < 0.01 && nested.inner === nested.last, nested);
  // That paragraph's line lies over the line below the table, and a click to the right of the line below still lands in it.
  const [cx, cy] = await a.ev(`(() => { const r = [...document.querySelectorAll(".pages .line")].find((l) => l.textContent.includes("After the table.")).querySelector("span:last-child").getBoundingClientRect(); return [r.right + 150, r.top + r.height / 2]; })()`);
  for (const type of ["mousePressed", "mouseReleased"]) await a.send("Input.dispatchMouseEvent", { type, x: cx, y: cy, button: "left", clickCount: 1 });
  await settle();
  const clicked = await a.ev(`pm().state.selection.$head.parent.textContent`);
  check(`${mode} opened: a click right of the line below the table lands in that line`, clicked === "After the table.", clicked);

  // The table buttons show only with the caret in a table.
  const before = await a.ev(`start(0)`);
  await a.ev(`select(${before + 1}, ${before + 1})`); await settle();
  check(`${mode} caret before the table: no table buttons`, !(await a.ev(`tablebar()`)), null);
  await clearNotice();
  await a.ev(`docxDemo.surface.table("row_below")`);
  await expect("table edit outside a table", ORIGINAL);
  check(`${mode} table edit outside a table: notice`, (await notice()).includes("table cell first"), await notice());
  await clearNotice();
  await caret(1, 0);
  check(`${mode} caret in a cell: table buttons`, await a.ev(`tablebar()`), null);

  // A row below Ada continues Ada's vertical merge, as the row below it does.
  await press("row_below");
  await expect("row below", ROW);
  check(`${mode} row below: editor keeps focus`, await a.ev(`pm().hasFocus()`), await a.ev(`document.activeElement?.id`));
  await caret(2, 0);
  if (b) {
    const local = await a.ev(`paintedCaret(".pages .caret.local")`);
    if (!local) throw new Error("The caret in the new cell was not painted");
    await waitForSharedCaret(a);
    await b.front(a);
    const remote = 'paintedCaret(".pages .caret:not(.local)")';
    await b.wait("remote caret in the new cell", `JSON.stringify(${remote}) === ${JSON.stringify(JSON.stringify(local))}`);
    check(`${mode} empty new cell has a remote caret before typing`, same(local, await b.ev(remote)), local);
    await a.front(b);
  }
  await type("Typed");
  await expect("typed in the new row", TYPED);
  const painted = await a.ev(`[...document.querySelectorAll(".pages .line span")].some((s) => s.textContent.includes("Typed"))`);
  check(`${mode} typed in the new row: painted`, painted, null);

  // A column right of Ada's.
  await caret(1, 0); await click("column_right");
  await expect("column right", COLUMN);
  if (mode === "local") check(`${mode} column right: export validates`, (await a.ev(`exported()`)) === true, await a.ev(`exported()`));
  await caret(0, 1); await click("remove_column");
  await expect("column removed", TYPED);

  await caret(0, 0); await click("row_above");
  await expect("row above the header", ABOVE);
  await caret(0, 0); await click("remove_row");
  await expect("row removed", TYPED);
  await caret(3, 1); await click("column_left");
  await expect("column left of a cell after a merge", LEFT);
  await caret(3, 1); await click("remove_column");
  await expect("that column removed", TYPED);

  // Right of a cell spanning two columns is after both, and halves the second; a cell after it starts two columns on.
  const w = await a.ev(`widths()`), half = (x) => Math.floor(x / 2);
  const right = [w[0], w[1], w[2] - half(w[2]), half(w[2])];
  const left = [...right.slice(0, 3), right[3] - half(right[3]), half(right[3])];
  const widths = async (label, want) => {
    check(`${mode} ${label}: widths`, same(await a.ev(`widths()`), want), [await a.ev(`widths()`), want]);
    if (b) { await b.front(a); check(`${mode} ${label}: other tab's widths`, same(await b.ev(`widths()`), want), await b.ev(`widths()`)); await a.front(b); }
  };
  await caret(1, 1); await click("column_right");
  await expect("column right of a spanning cell", SPAN_RIGHT);
  await widths("column right of a spanning cell", right);
  await caret(1, 2); await click("column_left");
  await expect("column left of a cell after a spanning cell", SPAN_LEFT);
  await widths("column left of a cell after a spanning cell", left);
  for (let i = 0; i < 2; i++) { await a.ev(`key("z", { metaKey: true })`); await settle(); }
  await expect("both undone", TYPED);
  await widths("both undone", w);

  // A row whose merged cell continues below it stays, and the notice says why.
  await clearNotice();
  await caret(1, 0); await click("remove_row");
  await expect("merged row refused", TYPED);
  check(`${mode} merged row refused: notice`, (await notice()).includes("merged cell"), await notice());
  await clearNotice();

  // What is typed after an edit goes where it goes in Word: into the first new cell, or the top cell of the column that took a removed one's place.
  const next = async (label, [r, c], edits, want) => {
    await caret(r, c);
    for (const edit of edits) { await click(edit); await settle(); }
    await type("*");
    await expect(`${label}, then typing`, want);
    for (let i = 0; i <= edits.length; i++) { await a.ev(`key("z", { metaKey: true })`); await settle(); }
    await expect(`${label}, undone`, TYPED);
  };
  const [names, ada, typed, inner] = TYPED;
  await next("column right", [1, 0], ["column_right"], [["Name", "*", "Role", "Notes"], ...COLUMN.slice(1)]);
  await next("column left", [3, 1], ["column_left"], [["Name", "Role", "*", "Notes"], ...LEFT.slice(1)]);
  await next("column right of a spanning cell", [1, 1], ["column_right"], [["Name", "Role", "Notes", "*"], ...SPAN_RIGHT.slice(1)]);
  await next("two columns right", [0, 0], ["column_right", "column_right"], [["Name", "", "*", "Role", "Notes"], ["Ada", "", "", ada[1]], ["", "", "Typed"], ["", "", ...inner]]);
  await next("row above", [0, 1], ["row_above"], [["*", "", ""], ...TYPED]);
  await next("row below", [0, 1], ["row_below"], [names, ["*", "", ""], ada, typed, inner]);
  // Ada's merged cell covers the start of the new row.
  await next("row below inside a merged cell", [1, 1], ["row_below"], [names, ["*Ada", ada[1]], [""], typed, inner]);
  await next("middle column removed", [0, 1], ["remove_column"], [["Name", "*Notes"], ada, typed, [inner[1]]]);
  await next("last column removed", [0, 2], ["remove_column"], [["Name", "*Role"], ada, typed, [inner[0]]]);
  if (b) {
    // Someone else's caret stays in its cell when a column is added beside it.
    await b.front(a);
    await b.ev(`select(cellPos(0, 1) + 2, cellPos(0, 1) + 2)`);
    await a.front(b);
    await caret(0, 0); await click("column_right"); await settle();
    await b.front(a);
    const { text, at } = await b.ev(`(({ $head }) => ({ text: $head.parent.textContent, at: $head.parentOffset }))(pm().state.selection)`);
    check("the other person's caret stays in its cell when a column is added", text === "Role" && at === 2, [text, at]);
    await a.front(b);
    await a.ev(`key("z", { metaKey: true })`);
    await expect("added column undone", TYPED);
  }

  await caret(1, 0); await click("remove_table");
  await settle();
  const removed = original.filter((t) => t !== "[table]");
  check(`${mode} table removed`, original.includes("[table]") && same(await a.ev(`texts()`), removed), [original, await a.ev(`texts()`)]);
  if (mode === "local") check(`${mode} table removed: export validates`, (await a.ev(`exported()`)) === true, await a.ev(`exported()`));

  for (let i = 0; i < 9; i++) { await a.ev(`key("z", { metaKey: true })`); await settle(); }
  await expect("all undone", ORIGINAL);
  check(`${mode} all undone: text`, same(await a.ev(`texts()`), original), await a.ev(`texts()`));
  check(`${mode}: no refusal left`, (await notice()) === "", await notice());
  const errors = [...a.errors, ...(b?.errors ?? [])];
  check(`${mode}: no exceptions`, errors.length === 0, errors);
}
