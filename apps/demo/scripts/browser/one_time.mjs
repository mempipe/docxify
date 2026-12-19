// Types in one-time text controls (w:temporary), in a line and around a
// paragraph, locally and in two shared tabs. Checks that typing removes the
// control and keeps the text where it was typed, that the caret stays after
// it, and that undo brings the control back.
//
//   node scripts/check-browser.mjs one_time

import { check } from "./harness.mjs";

export const fixture = "generated/control-one-time.docx";

export const helpers = `(() => {
  // Whether the engine still has the control, and where its content ends.
  window.field = (alias) => {
    const find = (n) => n.type === "content_control" && n.alias === alias ? n : (n.children ?? []).map(find).find(Boolean);
    const node = find(docxDemo.session.inspectNode(docxDemo.surface.inspection.stories[0].id));
    if (!node) return null;
    let to = null;
    pm().state.doc.descendants((n, at) => {
      if (n.attrs.id !== node.id) return;
      if (n.type.name === "inline_control") to = at + n.nodeSize - 1;
      else n.descendants((c, inner) => void (c.isInline && (to = at + 1 + inner + c.nodeSize)));
      return false;
    });
    return { to };
  };
  window.paragraphWith = (needle) => {
    let found = null;
    pm().state.doc.descendants((n) => {
      if (found === null && n.isTextblock && n.textContent.includes(needle)) found = n.textContent;
      return found === null;
    });
    return found;
  };
})()`;

export async function run(mode, a, b) {
  const original = await a.digest();
  for (const [alias, typed] of [["Name", "Name: Ada! today."], ["Notes", "Ada!"]]) {
    await a.ev(`select(field("${alias}").to, field("${alias}").to)`);
    await a.send("Input.insertText", { text: "Ada" });
    await a.paint();
    check(`${mode} typing in the one-time ${alias} removes the control`, await a.ev(`field("${alias}") === null`));
    await a.send("Input.insertText", { text: "!" });
    await a.paint();
    const text = await a.ev('paragraphWith("Ada")');
    check(`${mode} the caret stays after the text typed in ${alias}`, text === typed, text);
    if (b) {
      await b.front(a);
      check(`${mode} the other tab shows ${alias} removed with the typed text`,
        await b.ev(`field("${alias}") === null && paragraphWith("Ada") === ${JSON.stringify(typed)}`));
      await a.front(b);
    }
    for (let i = 0; i < 4 && (await a.digest()) !== original; i++) {
      await a.ev('key("z", { metaKey: true })');
      await a.paint();
    }
    check(`${mode} undo brings ${alias} back with its prompt`, (await a.digest()) === original);
  }
}
