// Undo puts the selection back where it was before the edit, and redo where
// the edit left it, as in Word, wherever the caret went in between. Someone
// else's caret stays beside its text.
//
//   node apps/demo/scripts/check-browser.mjs undo_caret

import { check } from "./harness.mjs";
import { helpers as tableHelpers } from "./table.mjs";

const table = "generated/table.docx";
export const fixtures = [table, "generated/lists.docx"];
export const helpers = tableHelpers;

export async function run(mode, a, b, fixture) {
  await a.front(b);
  const original = await a.digest();
  const key = async (name, options = {}) => {
    await a.ev(`key(${JSON.stringify(name)}, ${JSON.stringify(options)})`);
    await a.paint();
  };
  const undo = () => key("z", { metaKey: true });
  const redo = () => key("z", { metaKey: true, shiftKey: true });
  const type = async (text) => {
    await a.send("Input.insertText", { text });
    await a.paint();
  };
  const select = async (from, to = from) => {
    await a.ev(`select(${from}, ${to})`);
    await a.paint();
  };
  const edit = async (run) => {
    await a.ev(`docxDemo.surface.${run}`);
    await a.paint();
  };
  /** Each end of the selection: the path to its paragraph, and the text on each side of it. */
  const selection = (tab = a) =>
    tab.ev(`(() => { const end = ($pos) => { const path = Array.from({ length: $pos.depth }, (_, d) => $pos.index(d));
      const text = $pos.parent.textContent, at = $pos.parentOffset;
      return path.join(".") + " " + text.slice(0, at) + "|" + text.slice(at); };
      const { $anchor, $head } = pm().state.selection; return end($anchor) + " to " + end($head); })()`);

  // No edit here changes this paragraph.
  const other = fixture === table ? "cellPos(0, 2)" : `start(texts().indexOf("Nested bullet"))`;
  if (b) {
    await b.front(a);
    await b.ev(`select(${other} + 2, ${other} + 2)`);
    await a.front(b);
  }

  const places = fixture === table ? [["text", "start(0)"], ["cell", "cellPos(0, 1)"]] : [["list", `start(texts().indexOf("Bullet one"))`]];
  for (const [where, find] of places) {
    const first = await a.ev(find);
    const end = first + (await a.ev(`pm().state.doc.resolve(${first}).parent.content.size`));
    const split = async (at = first + 2) => {
      await select(at);
      await key("Enter");
    };
    // What to do before the edit, the selection to edit from, and the edit.
    const cases = {
      "typing": [null, [first + 2], () => type("xyz")],
      "typing at the end": [null, [end], () => type("xyz")],
      "typing over a selection": [null, [first + 1, first + 3], () => type("xyz")],
      "deleting a selection": [null, [first + 1, first + 3], () => key("Backspace")],
      "deleting a selection made backwards": [null, [first + 3, first + 1], () => key("Backspace")],
      "bold": [null, [first + 1, first + 3], () => key("b", { metaKey: true })],
      "Enter at the start": [null, [first], () => key("Enter")],
      "Enter in the middle": [null, [first + 2], () => key("Enter")],
      "Enter at the end": [null, [end], () => key("Enter")],
      "Enter over a selection": [null, [first + 1, first + 3], () => key("Enter")],
      "deleting across two paragraphs": [split, [first + 1, first + 5], () => key("Backspace")],
      "Delete between two paragraphs": [split, [first + 2], () => key("Delete")],
      "Delete before an empty paragraph": [() => split(end), [end], () => key("Delete")],
    };
    // In a list, Backspace at the start takes the bullet first, and Enter in an empty item ends the list.
    if (where !== "list") {
      const twice = async () => {
        await split();
        await key("Enter");
      };
      cases["Backspace between two paragraphs"] = [split, [first + 4], () => key("Backspace")];
      cases["Backspace after an empty paragraph"] = [twice, [first + 6], () => key("Backspace")];
      cases["Backspace in an empty paragraph"] = [twice, [first + 4], () => key("Backspace")];
      cases["Delete in an empty paragraph"] = [twice, [first + 4], () => key("Delete")];
      cases["Delete before an empty paragraph with text after it"] = [twice, [first + 2], () => key("Delete")];
    }
    if (where === "cell") {
      for (const change of ["row_above", "row_below", "column_left", "column_right", "remove_row", "remove_column", "remove_table"])
        cases[change] = [null, [first + 2], () => edit(`table("${change}")`)];
      cases["row_below, twice"] = [() => select(first + 2).then(() => edit('table("row_below")')), [first + 2], () => edit('table("row_below")')];
    }
    for (const [label, [prepare, from, change]] of Object.entries(cases)) {
      await prepare?.();
      const prepared = await a.digest();
      await select(...from);
      const before = await selection();
      await change();
      const after = await selection();
      const changed = await a.digest();
      check(`${mode} ${where}, ${label}: changes the document`, changed !== prepared);
      await select(label.startsWith("remove") ? "start(0)" : other);
      await undo();
      const back = await selection();
      check(`${mode} ${where}, ${label}: undo`, back === before && (await a.digest()) === prepared, `${back}, not ${before}`);
      await select(other);
      await redo();
      const again = await selection();
      check(`${mode} ${where}, ${label}: redo`, again === after && (await a.digest()) === changed, `${again}, not ${after}`);
      for (let i = 0; i < 4 && (await a.digest()) !== original; i++) await undo();
      check(`${mode} ${where}, ${label}: undo restores the file`, (await a.digest()) === original);
    }
  }

  if (!b) return;
  const text = fixture === table ? "Notes" : "Nested bullet";
  const stays = async (when) => {
    await b.front(a);
    const caret = await selection(b);
    check(`the other person's caret stays ${when}`, caret.endsWith(` ${text.slice(0, 2)}|${text.slice(2)}`), caret);
    await a.front(b);
  };
  await select((await a.ev(places.at(-1)[1])) + 2);
  await key("Enter");
  await stays("after a split");
  await undo();
  await stays("after its undo");

  // The other person's edit is elsewhere, but undo cannot know what became of the selected text.
  const first = await a.ev(places.at(-1)[1]);
  await select(first + 1, first + 3);
  await type("xyz");
  await b.front(a);
  await b.send("Input.insertText", { text: "!" });
  await b.paint();
  await a.front(b);
  await undo();
  const { empty, from } = await a.ev("(({ empty, from }) => ({ empty, from }))(pm().state.selection)");
  check("undo gives a caret after someone else's edit", empty && from === first + 3, { empty, from, first });
}
