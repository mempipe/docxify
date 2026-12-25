// Undoes and redoes edits that add, join and remove paragraphs, in the text
// and in a table cell, and checks that the caret goes to where the change ends.
//
//   node apps/demo/scripts/check-browser.mjs undo_caret

import { check, same } from "./harness.mjs";
import { helpers as tableHelpers } from "./table.mjs";

export const fixtures = ["generated/table.docx"];
export const helpers = tableHelpers;

export async function run(mode, a, b) {
  await a.front(b);
  const original = await a.digest();
  const key = async (name, options = {}) => {
    await a.ev(`key(${JSON.stringify(name)}, ${JSON.stringify(options)})`);
    await a.paint();
  };
  const undo = () => key("z", { metaKey: true });
  const select = async (from, to = from) => {
    await a.ev(`select(${from}, ${to})`);
    await a.paint();
  };
  /** Which paragraph after the one at `first` holds the caret, and the text on each side of it. */
  const caret = (first) =>
    a.ev(`(() => { const { $head } = pm().state.selection, $first = pm().state.doc.resolve(${first});
      const text = $head.parent.textContent, at = $head.parentOffset;
      const near = $head.depth === $first.depth && $head.start(-1) === $first.start(-1);
      return near ? $head.index(-1) - $first.index(-1) + ": " + text.slice(0, at) + "|" + text.slice(at) : "elsewhere, in " + text; })()`);

  for (const [where, find] of [["text", "start(0)"], ["cell", "cellPos(0, 1)"]]) {
    const first = await a.ev(find);
    const text = await a.ev(`pm().state.doc.resolve(${first}).parent.textContent`);
    const end = first + text.length;
    const [head, tail] = [text.slice(0, 2), text.slice(2)];
    const cases = {
      "typing": [() => select(first + 2), () => a.send("Input.insertText", { text: "xyz" }), `0: ${head}|${tail}`, `0: ${head}xyz|${tail}`],
      "deleting a selection": [() => select(first + 1, first + 3), () => key("Backspace"), `0: ${text.slice(0, 3)}|${text.slice(3)}`, `0: ${text[0]}|${text.slice(3)}`],
      "typing over a selection": [
        () => select(first + 1, first + 3), () => a.send("Input.insertText", { text: "xyz" }),
        `0: ${text.slice(0, 3)}|${text.slice(3)}`, `0: ${text[0]}xyz|${text.slice(3)}`],
      "Enter at the start": [() => select(first), () => key("Enter"), `0: |${text}`, `1: |${text}`],
      "Enter in the middle": [() => select(first + 2), () => key("Enter"), `0: ${head}|${tail}`, `1: |${tail}`],
      "Enter at the end": [() => select(end), () => key("Enter"), `0: ${text}|`, "1: |"],
      "joining two paragraphs": [async () => { await select(first + 2); await key("Enter"); }, () => key("Backspace"), `1: |${tail}`, `0: ${head}|${tail}`],
      "joining an empty paragraph": [async () => { await select(end); await key("Enter"); }, () => key("Backspace"), "1: |", `0: ${text}|`],
      "joining two empty paragraphs": [
        async () => { await select(first, end); await key("Backspace"); await key("Enter"); },
        () => key("Backspace"), "1: |", "0: |"],
      "deleting across two paragraphs": [
        async () => { await select(first + 2); await key("Enter"); await select(first + 1, first + 5); },
        () => key("Backspace"), `1: ${tail[0]}|${tail.slice(1)}`, `0: ${head[0]}|${tail.slice(1)}`],
    };
    for (const [label, [prepare, edit, undone, redone]] of Object.entries(cases)) {
      await prepare();
      await edit();
      await a.paint();
      await undo();
      const back = await caret(first);
      check(`${mode} ${where}, ${label}: undo`, back === undone, back);
      await key("z", { metaKey: true, shiftKey: true });
      const again = await caret(first);
      check(`${mode} ${where}, ${label}: redo`, again === redone, again);
      for (let i = 0; i < 4 && (await a.digest()) !== original; i++) await undo();
      check(`${mode} ${where}, ${label}: undo restores the file`, (await a.digest()) === original);
    }
  }

  // This cell opens with a table. Taking it out leaves nothing before the change in the cell.
  const nested = await a.ev("cellPos(2, 0) + 3");
  await select(nested);
  const inside = await a.ev("pm().state.selection.$head.parent.textContent");
  check(`${mode} the caret is in the nested table`, inside === "Inner A", inside);
  await a.ev('docxDemo.surface.table("remove_table")');
  await undo();
  await key("z", { metaKey: true, shiftKey: true });
  const path = await a.ev("(() => { const { $head } = pm().state.selection; return [$head.index(1), $head.index(2), $head.parent.textContent]; })()");
  check(`${mode} redo of removing the nested table leaves the caret in its cell`, same(path, [2, 0, ""]), path);
  await undo();
  check(`${mode} undo restores the nested table`, (await a.digest()) === original);
}
