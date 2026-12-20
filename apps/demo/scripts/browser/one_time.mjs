// Types in one-time text controls (w:temporary), in a line and around a
// paragraph, locally and in two shared tabs, and joins the two paragraphs of
// another. Checks that the edit removes the control and keeps the text where
// it was, that the caret stays in place, and that undo brings the control back.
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
  window.startOf = (needle) => {
    let at = null;
    pm().state.doc.descendants((n, pos) => {
      if (at === null && n.isTextblock && n.textContent.includes(needle)) at = pos + 1;
      return at === null;
    });
    return at;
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

  await a.ev('select(startOf("Second step"), startOf("Second step")); key("Backspace")');
  await a.paint();
  check(`${mode} joining the paragraphs of the one-time Steps removes the control`, await a.ev('field("Steps") === null'));
  await a.send("Input.insertText", { text: "|" });
  await a.paint();
  const joined = await a.ev('paragraphWith("step")');
  check(`${mode} the caret stays where the Steps paragraphs joined`, joined === "First step|Second step", joined);
  if (b) {
    await b.front(a);
    check(`${mode} the other tab shows Steps removed and joined`,
      await b.ev('field("Steps") === null && paragraphWith("step") === "First step|Second step"'));
    await a.front(b);
  }
  for (let i = 0; i < 4 && (await a.digest()) !== original; i++) {
    await a.ev('key("z", { metaKey: true })');
    await a.paint();
  }
  check(`${mode} undo brings Steps back with both paragraphs`, (await a.digest()) === original);
}
