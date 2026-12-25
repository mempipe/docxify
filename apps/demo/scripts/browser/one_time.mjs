// Types in one-time text controls (w:temporary), in a line and around a
// paragraph, locally and in two shared tabs, and joins the two paragraphs of
// another. Splits, types and deletes at one-time controls inside another.
// Checks that the edit removes the control and keeps the text where it was,
// that the caret stays in place, and that undo brings the control back.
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

  // What the next letter joins after the edit, and after its undo, where it
  // replaces the text that was selected before the edit. The edit and that
  // letter each remove the control they are directly in.
  const nested = async (label, edit, expected, undone) => {
    await edit();
    await a.paint();
    const type = async (text) => {
      await a.send("Input.insertText", { text });
      await a.paint();
    };
    const undo = async () => {
      for (let i = 0; i < 4 && (await a.digest()) !== original; i++) {
        await a.ev('key("z", { metaKey: true })');
        await a.paint();
      }
      check(`${mode} ${label}: undo restores the file`, (await a.digest()) === original);
    };
    await type("X");
    const shown = `JSON.stringify([...["Group", "Order", "Item", "Kept"].filter(field), paragraphWith("X")])`;
    const got = await a.ev(shown);
    check(`${mode} ${label}: the caret stays`, got === JSON.stringify(expected), got);
    if (b) {
      await b.front(a);
      check(`${mode} ${label}: the other tab agrees`, (await b.ev(shown)) === got);
      await a.front(b);
    }
    await undo();
    if (!undone) return;
    await type("#");
    const again = await a.ev('paragraphWith("#")');
    check(`${mode} ${label}: the selection is back after undo`, again === undone, again);
    await undo();
  };
  const press = async (key) => {
    for (const type of ["keyDown", "keyUp"]) {
      await a.send("Input.dispatchKeyEvent", { type, key, code: key, windowsVirtualKeyCode: 8 });
    }
  };
  const item = (from, to) => a.ev(`select(field("Item").to + ${from}, field("Item").to + ${to})`);
  await nested("Enter at the end of Item", async () => {
    await item(0, 0);
    await a.ev('key("Enter")');
  }, ["Item", "Kept", "XTail"]);
  await nested("typing in the middle of Item", async () => {
    await item(-2, -2);
    await a.send("Input.insertText", { text: "Q" });
  }, ["Group", "Kept", "StartAQXdaTail"], "StartA#daTail");
  // A browser can replace the control's element while it takes in a letter.
  await nested("typing in an Item the browser rebuilt", async () => {
    await item(-1, -1);
    await a.ev(`(() => {
      const { id } = pm().state.selection.$from.parent.attrs;
      const span = pm().dom.querySelector('.inline-control[data-node="' + id + '"]');
      const copy = span.cloneNode(true);
      span.replaceWith(copy);
      getSelection().collapse(document.createTreeWalker(copy.querySelector(".control-value"), NodeFilter.SHOW_TEXT).nextNode(), 2);
      document.execCommand("insertText", false, "Q");
    })()`);
  }, ["Group", "Kept", "StartAdQXaTail"], "StartAd#aTail");
  await nested("deleting Item past its end", async () => {
    await item(-3, 1);
    await press("Backspace");
  }, ["Group", "Kept", "StartXTail"], "Start#Tail");
  await nested("typing over the paragraphs of a control that stays", async () => {
    await a.ev('select(startOf("Left") + 2, startOf("Right") + 2)');
    await a.send("Input.insertText", { text: "Q" });
  }, ["Group", "Order", "Item", "Kept", "LeQXght"]);
  await a.ev('author("Alice"); toggleTracking()');
  await nested("a tracked Backspace in Item", async () => {
    await item(-3, -2);
    await press("Backspace");
  }, ["Group", "Kept", "StartXdaTail"], "Start#daTail");
  await a.ev("toggleTracking()");
}
