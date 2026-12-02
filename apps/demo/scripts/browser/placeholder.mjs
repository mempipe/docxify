// Types in text controls that show their placeholders, in a line, around a
// paragraph and around a table cell, locally and in two shared tabs. Checks
// that a placeholder is replaced whole, is not deleted, and shows again as the
// file had it when the control is emptied.
//
//   node scripts/check-browser.mjs placeholder

import { check, click, waitForSharedCaret } from "./harness.mjs";

export const fixture = "generated/control-placeholders.docx";

export const helpers = `(() => {
  // A control as the engine has it, and where its content is in the view.
  window.field = (alias) => {
    const find = (n) => n.type === "content_control" && n.alias === alias ? n : (n.children ?? []).map(find).find(Boolean);
    const node = find(docxDemo.session.inspectNode(docxDemo.surface.inspection.stories[0].id));
    if (!node) return null;
    const text = (n) => n.type === "text" ? n.text : (n.children ?? []).map(text).join("");
    const held = node.children?.[0]?.type === "cell" ? node.children[0].id : node.id;
    const kinds = [];
    let to = null;
    const add = (n, at) => { kinds.push(n.type.name); to = at + n.nodeSize; };
    pm().state.doc.descendants((n, at) => {
      if (n.attrs.id !== held) return;
      if (n.type.name === "inline_control") {
        to = at + n.nodeSize - 1;
        if (!n.childCount) kinds.push("inline_control");
        else n.forEach(c => kinds.push(c.type.name));
      } else n.descendants((c, inner) => void (c.isInline && add(c, at + 1 + inner)));
      return false;
    });
    return { placeholder: !!node.placeholder, text: text(node), kinds, to };
  };
  window.reopenedNameAndCountry = () => {
    const saved = docxDemo.engine.open(docxDemo.session.replica.export());
    const pair = saved.inspect().stories[0].children.find(p => p.children?.some(c => c.alias === "Country"));
    saved.free();
    return pair.children.map(c => c.alias ?? c.children?.map(t => t.text).join(""));
  };
  window.copySelection = () => {
    const data = new DataTransfer();
    pm().dom.dispatchEvent(new ClipboardEvent("copy", { clipboardData: data, bubbles: true, cancelable: true }));
    return data;
  };
  window.center = (text) => {
    const e = [...document.querySelectorAll(".pages .line > span")].find((s) => s.textContent.includes(text));
    e.scrollIntoView({ block: "center", inline: "center" });
    const r = e.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  };
})()`;

async function backspace(t) {
  for (const type of ["keyDown", "keyUp"]) await t.send("Input.dispatchKeyEvent", { type, key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 });
  await t.paint();
}

async function paste(tab, text) {
  await tab.ev(`(() => {
    const data = new DataTransfer();
    data.setData("text/plain", ${JSON.stringify(text)});
    pm().dom.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
  })()`);
}

async function checkLockedCell(mode, tab) {
  const original = await tab.digest();
  for (const target of ["label", "blank space"]) {
    await tab.ev('select(field("Name").to, field("Name").to)');
    const [x, y] = await tab.ev(`(() => {
      const [x, y] = center("Product");
      if (${target === "label"}) return [x, y];
      const hits = document.elementsFromPoint(x, y);
      const label = hits.find(e => e.textContent === "Product" && e.matches(".line > span"));
      const cell = hits.find(e => e.matches(".cell"));
      return [(label.getBoundingClientRect().right + cell.getBoundingClientRect().right) / 2, y];
    })()`);
    for (const type of ["mousePressed", "mouseReleased"]) {
      await tab.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    }
    await tab.send("Input.dispatchKeyEvent", { type: "keyDown", key: "x", code: "KeyX", text: "x", windowsVirtualKeyCode: 88 });
    await tab.send("Input.dispatchKeyEvent", { type: "keyUp", key: "x", code: "KeyX", windowsVirtualKeyCode: 88 });
    await tab.paint();
    check(`${mode} typing after clicking the locked cell's ${target} leaves the export untouched`, await tab.digest() === original);
  }
}

async function checkWrappedControlCaret(mode, tab) {
  const name = "Long name ".repeat(24);
  const country = "International".repeat(18);
  await tab.ev('select(field("Country").to, field("Country").to)');
  await paste(tab, country);
  await tab.ev('select(field("Name").to - field("Name").text.length, field("Name").to)');
  await paste(tab, name);

  // The unbroken country value starts on a new line after Name's trailing space.
  const caretTop = () => tab.ev('document.querySelector(".caret.local").getBoundingClientRect().top');
  await tab.ev('select(field("Name").to, field("Name").to)');
  await tab.paint();
  const endOfName = await caretTop();
  await tab.ev('key("ArrowRight")');
  await tab.paint();
  check(`${mode} the caret between wrapped controls stays on the line it left`,
    await tab.ev('pm().state.selection.head === field("Name").to + 1') && await caretTop() === endOfName);
  await tab.ev('key("ArrowDown")');
  await tab.send("Input.insertText", { text: "!" });
  await tab.paint();
  const values = await tab.ev('[field("Name").text, field("Country").text]');
  check(`${mode} typing after ArrowDown enters Country on the next line`,
    values[0] === name && values[1].includes("!") && values[1].replace("!", "") === country, values);
  for (let i = 0; i < 3; i++) { await tab.ev('key("z", { metaKey: true })'); await tab.paint(); }
}

async function checkCityParagraph(mode, tab) {
  const [x, y] = await tab.ev('center("Ada!")');
  for (const type of ["mousePressed", "mouseReleased"]) {
    await tab.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 3 });
  }
  const selected = await tab.ev('pm().state.doc.textBetween(pm().state.selection.from, pm().state.selection.to)');
  check(`${mode} triple-clicking City selects its label and value`, selected === "City: Ada!", selected);

  const first = await tab.ev('field("City").to - 4');
  await tab.ev(`select(${first}, ${first}); docxDemo.surface.list("bullet")`);
  for (const anchor of [first, first - 2]) {
    await tab.ev(`select(${anchor}, ${first}); key("Tab")`);
    const level = await tab.ev('pm().state.doc.resolve(field("City").to).node(-1).attrs.list.level');
    check(`${mode} Tab ${anchor === first ? "at the start of City" : "across its label and field edge"} keeps the list level`, level === 0, level);
  }
  await tab.ev('key("z", { metaKey: true }); select(field("City").to, field("City").to)');
}

async function checkFieldDeletion(mode, tab) {
  const press = async (key, modifiers, command) => {
    for (const type of ["keyDown", "keyUp"]) {
      await tab.send("Input.dispatchKeyEvent", {
        type, key, code: key, windowsVirtualKeyCode: key === "Delete" ? 46 : 8, modifiers,
        ...(type === "keyDown" ? { commands: [command] } : {}),
      });
    }
    await tab.paint();
  };
  const original = await tab.digest();
  await tab.ev('select(field("City").to, field("City").to)');
  await tab.send("Input.insertText", { text: "Paris" });
  await tab.paint();
  const filled = await tab.digest();
  const cityEnd = await tab.ev('field("City").to');
  for (const [offset, key, modifiers, command, inside] of [
    [1, "Backspace", 1, "deleteWordBackward", cityEnd],
    [1, "Backspace", 8, "deleteBackward", cityEnd],
    [-6, "Delete", 1, "deleteWordForward", cityEnd - 5],
  ]) {
    await tab.ev(`select(${cityEnd + offset}, ${cityEnd + offset})`);
    await press(key, modifiers, command);
    check(`${mode} ${command} beside City steps inside its value`,
      await tab.digest() === filled && await tab.ev("pm().state.selection.head") === inside);
  }

  for (const [alias, offset, modifiers, command, remaining] of [
    ["City", 0, 1, "deleteWordBackward", "City: "],
    ["City", -2, 4, "deleteToBeginningOfLine", "is"],
    ["City", 0, 4, "deleteToBeginningOfLine", ""],
    ["Name", 0, 4, "deleteToBeginningOfLine", ""],
    ["Name", 0, 8, "deleteBackward", "Ad"],
  ]) {
    await tab.ev(`{ const pos = field("${alias}").to + ${offset}; select(pos, pos); }`);
    await press("Backspace", modifiers, command);
    const actual = await tab.ev(`(() => {
      const f = field("${alias}");
      const paragraph = f && pm().state.doc.resolve(f.to).node(-1).textContent;
      return { paragraph, prompt: f?.placeholder, country: field("Country")?.placeholder };
    })()`);
    check(`${mode} ${command} in ${alias} at offset ${offset} preserves the fields and deletes the requested text`,
      actual.paragraph === remaining && actual.prompt === (alias === "City" && offset === 0) && actual.country === true, actual);
    await tab.ev('key("z", { metaKey: true })');
    await tab.paint();
    check(`${mode} one undo restores the value after ${command} in ${alias} at offset ${offset}`, await tab.digest() === filled);
  }
  await tab.ev('select(field("City").to - 5, field("City").to)');
  await backspace(tab);
  check(`${mode} clearing City restores the original form`, await tab.digest() === original);
}

async function composeJapanese(a) {
  await a.send("Input.imeSetComposition", { text: "に", selectionStart: 1, selectionEnd: 1 });
  await a.send("Input.imeSetComposition", { text: "日本", selectionStart: 2, selectionEnd: 2 });
  await a.send("Input.insertText", { text: "日本" });
  await a.paint();
}

async function checkFieldComposition(mode, a, tracking, alias) {
  const original = await a.digest();
  await click(a, alias.toLowerCase());
  await composeJapanese(a);
  const value = await a.ev(`field("${alias}")`);
  check(`${mode} ${tracking} composition commits its final value in ${alias}`, value.text === "日本" && !value.placeholder, value);
  await a.ev('key("z", { metaKey: true })'); await a.paint();
  check(`${mode} ${tracking} one undo restores the document after composition`, (await a.digest()) === original);
}

async function checkComposedReplacement(mode, a, b) {
  const original = await a.digest();
  const selectName = async () => {
    await click(a, "country");
    await a.ev('{ const { to, text } = field("Name"); select(to + 1, to - text.length - 1); }');
  };
  await selectName();
  if (b) await waitForSharedCaret(a);
  await composeJapanese(a);
  if (b) await waitForSharedCaret(a);
  const reopened = await a.ev("reopenedNameAndCountry()");
  check(`${mode} composing over the whole Name control replaces it in the DOCX`, JSON.stringify(reopened) === '["日本","Country"]', reopened);
  await a.ev('key("z", { metaKey: true })'); await a.paint();
  check(`${mode} one undo restores the form after composing over Name`, await a.digest() === original);

  await selectName();
  await a.send("Input.imeSetComposition", { text: "に", selectionStart: 1, selectionEnd: 1 });
  if (b) {
    await b.ev('select(field("City").to, field("City").to)');
    await paste(b, "Oslo");
  }
  await a.send("Input.imeSetComposition", { text: "", selectionStart: 0, selectionEnd: 0 });
  await a.paint();
  check(`${mode} canceling composition preserves Name and releases native input`, await a.ev('field("Name")?.text === "Ada" && !pm().composing'));
  if (b) {
    await a.wait("the peer's City edit after cancellation", 'field("City").text === "Oslo"');
    await b.ev("docxDemo.session.undo()");
    await a.wait("the peer's undo", 'field("City").placeholder');
  }
  check(`${mode} cancellation leaves the original form intact`, await a.digest() === original);
}

async function checkFieldSplit(mode, a, tracking) {
  for (const side of ["start", "end"]) {
    await a.ev(`{ const p = field("Name").to - ${side === "start" ? 3 : 0}; select(p, p); }`);
    await paste(a, "one\ntwo"); await a.paint();
    await a.send("Input.insertText", { text: "!" }); await a.paint();
    const actual = await a.ev('({ field: field("Name").text, beforeCaret: pm().state.selection.$head.parent.textBetween(0, pm().state.selection.$head.parentOffset) })');
    check(`${mode} ${tracking} typing follows multiline paste at the ${side} of Name`,
      actual.field === "Ada" && actual.beforeCaret === "two!", actual);
    for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }
  }
  await a.ev('select(field("City").to, field("City").to); key("Enter")');
  await a.paint();
  await a.send("Input.insertText", { text: "!" }); await a.paint();
  check(`${mode} ${tracking} typing after Enter at empty City goes in the new paragraph`,
    await a.ev('field("City").placeholder && pm().state.selection.$head.parent.type.name === "paragraph" && pm().state.selection.$head.parent.textBetween(0, pm().state.selection.$head.parentOffset) === "!"'));
  for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }
}

export async function run(mode, a, b) {
  await a.front(b);
  const original = await a.digest();
  const notice = () => a.ev(`document.getElementById("notice").textContent`);
  const atoms = (field) => field.kinds.length > 0 && field.kinds.every((kind) => kind === "inline_atom" || kind === "inline_control");

  await a.ev('select(field("Country").to, field("Country").to)');
  const { result: { root } } = await a.send("DOM.getDocument");
  const { result: { nodeId } } = await a.send("DOM.querySelector", { nodeId: root.nodeId, selector: ".ProseMirror:focus" });
  const { result: { nodes } } = await a.send("Accessibility.queryAXTree", { nodeId, role: "group", accessibleName: "Country, Enter a country." });
  check(`${mode} the focused editor exposes Country's visible prompt as a named group`, nodes.length === 1);

  const copied = await a.ev(`(() => {
    select(field("City").to, field("City").to);
    key("a", { metaKey: true });
    const data = copySelection();
    const html = new DOMParser().parseFromString(data.getData("text/html"), "text/html");
    return {
      text: { "plain text": data.getData("text/plain"), HTML: html.body.textContent },
      cells: [...html.querySelectorAll("tr > td")].map(cell => cell.textContent),
      labelledControl: html.querySelector(".inline-control[aria-label]")?.outerHTML ?? null,
    };
  })()`);
  check(`${mode} copied inline prompts use their visible text without a duplicate label`, copied.labelledControl === null, copied.labelledControl);
  check(`${mode} copied HTML keeps the locked label in its table cell`,
    JSON.stringify(copied.cells) === JSON.stringify(["Product", "Enter the product."]), copied.cells);
  for (const [format, text] of Object.entries(copied.text)) {
    check(`${mode} copying the form as ${format} includes its value and visible prompts`,
      ["Ada", "Enter a city.", "Enter notes.", "Enter the product.", "Enter a country."].every(value => text.includes(value)) && !text.includes("\u200b"), text);
  }
  for (const [alias, prompt] of [["Notes", "Enter notes."], ["Product", "Enter the product."]]) {
    const selected = await a.ev(`(() => {
      const { to, kinds } = field("${alias}");
      select(to - kinds.length, to);
      return copySelection().getData("text/plain");
    })()`);
    check(`${mode} copying the selected ${alias} prompt preserves its text`, selected === prompt, selected);
  }

  await checkComposedReplacement(mode, a, b);
  await checkFieldDeletion(mode, a);
  await checkWrappedControlCaret(mode, a);
  await checkFieldComposition(mode, a, "untracked", "City");
  await click(a, "country");
  await a.send("Input.insertText", { text: "JP" }); await a.paint();
  await a.ev('key("z", { metaKey: true })'); await a.paint();
  await checkFieldComposition(mode, a, "untracked", "Country");
  await click(a, "country");
  await a.ev('key("ArrowLeft")');
  await composeJapanese(a);
  const between = await a.ev("reopenedNameAndCountry()");
  check(`${mode} composition between adjacent controls reopens as text between them`, JSON.stringify(between) === '["Name","日本","Country"]', between);
  await a.ev('key("z", { metaKey: true })'); await a.paint();
  check(`${mode} one undo restores the form after composing between controls`, await a.digest() === original);
  await checkFieldSplit(mode, a, "untracked");
  const empty = await a.ev('field("City").to');
  await a.ev(`select(${empty - 1}, ${empty - 1})`);
  for (const [key, delta] of [["ArrowRight", 0], ["ArrowRight", 1], ["ArrowLeft", 0], ["ArrowLeft", -1]]) {
    const code = key === "ArrowRight" ? 39 : 37;
    for (const type of ["keyDown", "keyUp"]) await a.send("Input.dispatchKeyEvent", { type, key, code: key, windowsVirtualKeyCode: code });
    check(`${mode} ${key} reaches the ${delta === 0 ? "inside" : delta < 0 ? "left outside" : "right outside"} caret of an empty City`,
      await a.ev("pm().state.selection.head") === empty + delta);
  }

  for (const [alias, offset] of [["City", 0], ["Name", 1]]) {
    await a.ev(`select(field("${alias}").to - ${offset}, field("${alias}").to - ${offset})`);
    await a.paint();
    check(`${mode} a focused caret is painted inside ${alias}`, await a.ev('document.querySelectorAll(".pages .caret.local").length') === 1);
  }

  await a.ev('select(field("Name").to - 2, field("Name").to - 1); key("b", { metaKey: true })');
  await a.paint();
  check(`${mode} bolding one letter of Name formats its whole value`, await a.ev(`(() => {
    const fieldNode = pm().state.doc.resolve(field("Name").to).parent;
    return fieldNode.textContent === "Ada" && fieldNode.content.content.every(n => n.marks.find(m => m.type.name === "run")?.attrs.info.effective.bold);
  })()`));
  await a.ev('key("z", { metaKey: true })'); await a.paint();

  // Give City ordinary text on both sides, then replace across one edge at a time.
  await a.ev(`select(${empty + 1}, ${empty + 1})`);
  await a.send("Input.insertText", { text: " today" }); await a.paint();
  await a.ev(`select(${empty}, ${empty})`);
  await a.send("Input.insertText", { text: "Paris" }); await a.paint();
  const end = await a.ev('field("City").to');
  const start = end - "Paris".length;
  await a.ev(`select(${end - 2}, ${end + 3})`);
  for (const candidate of ["に", "日本"]) {
    await a.send("Input.imeSetComposition", { text: candidate, selectionStart: candidate.length, selectionEnd: candidate.length });
    await a.paint();
    const preview = await a.ev(`(() => {
      const line = [...document.querySelectorAll(".pages .line")].find(line => line.textContent.startsWith("City: "));
      return line && { text: line.textContent, value: [...line.querySelectorAll("[data-control]")].map(s => s.textContent).join("") };
    })()`);
    check(`${mode} composing across City's end paints ${candidate} inside City`,
      preview?.value === `Par${candidate}` && preview.text === `City: Par${candidate}oday`, preview);
  }
  await a.send("Input.insertText", { text: "日本" }); await a.paint();
  check(`${mode} the committed candidate belongs to City`, (await a.ev('field("City")')).text === "Par日本");
  await a.ev('key("z", { metaKey: true })'); await a.paint();
  for (const [from, to, expected, paragraph] of [
    [start - 3, start + 2, "ris", "CityX!ris today"],
    [end - 2, end + 3, "ParX!", "City: ParX!oday"],
  ]) {
    await a.ev(`select(${from}, ${to})`);
    await paste(a, "X"); await a.paint();
    await a.send("Input.insertText", { text: "!" }); await a.paint();
    const actual = await a.ev(`({ field: field("City").text, paragraph: pm().state.doc.resolve(field("City").to).node(-1).textContent })`);
    check(`${mode} typing after a paste across a City edge leaves ${expected} in City`,
      actual.field === expected && actual.paragraph === paragraph, actual);
    for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }
  }
  for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }

  // At their shared edge, a click still identifies one particular field.
  const clickLeadingEdge = async (word) => {
    const [x, y] = await a.ev(`(() => {
      const e = [...document.querySelectorAll(".pages .line > span")].find(s => s.textContent.includes(${JSON.stringify(word)}));
      e.scrollIntoView({ block: "center" });
      const r = e.getBoundingClientRect();
      return [r.left + 1, r.top + r.height / 2];
    })()`);
    for (const type of ["mousePressed", "mouseReleased"]) await a.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  };
  await clickLeadingEdge("country");
  await a.send("Input.insertText", { text: "UK" }); await a.paint();
  check(`${mode} clicking Country fills Country and preserves Name`, (await a.ev('field("Country")')).text === "UK" && (await a.ev('field("Name")')).text === "Ada");
  await clickLeadingEdge("UK");
  await a.send("Input.insertText", { text: "X" }); await a.paint();
  check(`${mode} the leading edge of a filled Country still belongs to Country`, (await a.ev('field("Country")')).text === "XUK" && (await a.ev('field("Name")')).text === "Ada");
  await a.ev('key("z", { metaKey: true })'); await a.paint();
  await a.ev('key("z", { metaKey: true })'); await a.paint();

  await a.ev('select(field("Name").to, field("Name").to)');
  for (let i = 0; i < 3; i++) await backspace(a);
  const cleared = await a.ev('field("Name")');
  check(`${mode} clearing a prefilled field keeps it addressable`, cleared?.text === "" && cleared.kinds.join() === "inline_control", cleared);
  const caret = () => a.ev('({pos:pm().state.selection.head, name:field("Name"), country:field("Country")})');
  check(`${mode} clearing leaves the caret inside Name`, (await a.ev('pm().state.selection.head')) === cleared?.to, await caret());
  await backspace(a);
  check(`${mode} Backspace in the empty field removes the field`, (await a.ev('field("Name")')) === null, await caret());
  for (let i = 0; i < 4; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }

  await a.ev('select(field("Name").to - 3, field("Name").to)');
  for (const type of ["keyDown", "keyUp"]) await a.send("Input.dispatchKeyEvent", { type, key: "Delete", code: "Delete", windowsVirtualKeyCode: 46 });
  await a.paint();
  check(`${mode} deleting exactly the value keeps the field`, (await a.ev('field("Name")'))?.text === "");
  await a.send("Input.insertText", { text: "Bob" }); await a.paint();
  check(`${mode} retyping fills the same Name field`, (await a.ev('field("Name")'))?.text === "Bob", await caret());
  for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }

  for (const [alias, word] of [["City", "city"], ["Notes", "notes"], ["Product", "product"]]) {
    const before = await a.ev(`field("${alias}")`);
    check(`${mode} ${alias}: the placeholder is drawn, and is not text to edit`, before.placeholder && atoms(before), before);

    if (alias === "Product") await checkLockedCell(mode, a);
    await click(a, word); await a.paint();
    await a.send("Input.insertText", { text: "Ada" }); await a.paint();
    let now = await a.ev(`field("${alias}")`);
    check(`${mode} ${alias}: typing on the placeholder replaces it whole`, !now.placeholder && now.text === "Ada" && now.kinds.join() === "text", now);
    await a.send("Input.insertText", { text: "!" }); await a.paint();
    check(`${mode} ${alias}: the caret stays after what was typed`, (await a.ev(`field("${alias}")`)).text === "Ada!", await a.ev(`field("${alias}")`));

    if (alias === "City") await checkCityParagraph(mode, a);
    for (let i = 0; i < 4; i++) await backspace(a);
    now = await a.ev(`field("${alias}")`);
    check(`${mode} ${alias}: the emptied control shows its placeholder as the file had it`,
      now.placeholder && now.text === before.text && atoms(now) && (await a.digest()) === original, now);

    if (alias === "City") continue;
    // The placeholder of a control around a paragraph or a cell is not deleted.
    await a.ev(`select(${now.to}, ${now.to})`);
    await backspace(a);
    const after = await a.ev(`field("${alias}")`);
    check(`${mode} ${alias}: Backspace beside the placeholder changes nothing`,
      after.kinds.join() === before.kinds.join() && (await a.digest()) === original, after);
  }

  // A control in a line is one item while it shows its placeholder, and is deleted as one.
  const { to } = await a.ev(`field("City")`);
  await a.ev(`select(${to}, ${to})`);
  await backspace(a);
  check(`${mode} City: Backspace after the empty control removes it`, (await a.ev(`field("City")`)) === null);
  await a.ev(`key("z", { metaKey: true })`); await a.paint();
  check(`${mode} City: undo brings the control back`, (await a.digest()) === original);

  if (b) {
    await click(a, "product"); await a.paint();
    await a.send("Input.insertText", { text: "Ada" }); await a.paint();
    await b.front(a);
    const theirs = await b.ev(`field("Product")`);
    check(`${mode} the other tab shows what was typed in the cell`, theirs.text === "Ada" && theirs.kinds.join() === "text", theirs);
    await click(b, "Ada"); await b.paint();
    await b.ev(`select(${theirs.to}, ${theirs.to})`);
    for (let i = 0; i < 3; i++) await backspace(b);
    await a.front(b);
    const mine = await a.ev(`field("Product")`);
    check(`${mode} this tab shows the placeholder again when the other tab empties the cell`, mine.placeholder && mine.kinds.every((kind) => kind === "inline_atom" || kind === "inline_control"), mine);
  }

  for (const alias of ["City", "Notes", "Product"]) {
    const before = await a.ev(`field("${alias}")`);
    await a.ev(`select(${before.to}, ${before.to})`);
    await paste(a, "pq");
    await a.paint();
    await a.send("Input.insertText", { text: "r" }); await a.paint();
    check(`${mode} ${alias}: typing follows a single-line paste inside the control`, (await a.ev(`field("${alias}")`)).text === "pqr");
    for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }
  }

  {
    const undo = async (times) => { for (let i = 0; i < times; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); } };
    const before = await a.ev(`field("City")`);
    await a.ev(`select(${before.to}, ${before.to})`);
    await a.send("Input.insertText", { text: "Hello" }); await a.paint();
    const typed = await a.ev(`field("City")`);
    await a.ev(`select(${typed.to - 8}, ${typed.to - 2})`); await backspace(a);
    const rest = await a.ev(`field("City")`);
    if (rest) { await a.ev(`select(${rest.to - 2}, ${rest.to})`); await backspace(a); }
    const emptied = await a.ev(`field("City")`);
    check(`${mode} City: emptied after a deletion that began before it, the control shows its placeholder`, rest?.text === "lo" && !!emptied?.placeholder, [rest, emptied]);
    await undo(3);

    {
      const pos = before.to;
      await a.ev(`select(${pos}, ${pos}); key("Enter", { shiftKey: true })`); await a.paint();
      await a.send("Input.insertText", { text: "z" }); await a.paint();
      const after = await a.ev(`field("City")`);
      check(`${mode} City: typing follows Shift+Enter inside the empty field`, after?.kinds.join() === "inline_atom,text" && after.text === "z", after);
      await undo(2);
    }

    await a.ev(`select(${before.to}, ${before.to})`);
    await a.ev(`(async () => { const c = new OffscreenCanvas(4, 4); c.getContext("2d").fillRect(0, 0, 4, 4); docxDemo.surface.picture(await c.convertToBlob({ type: "image/png" })); })()`);
    await a.wait("the picture in City", `field("City")?.placeholder === false`);
    await a.paint();
    await a.send("Input.insertText", { text: "Z" }); await a.paint();
    const pictured = await a.ev(`field("City")`);
    check(`${mode} City: typing follows a picture inside the control`, pictured?.kinds.join() === "inline_atom,text" && pictured.text === "Z", pictured);
    await undo(2);
    check(`${mode} City: undo restores the original`, (await a.digest()) === original);
  }

  for (const alias of ["Notes", "Product"]) {
    const before = await a.ev(`field("${alias}")`);
    const start = before.to - before.kinds.length;
    await a.ev(`select(${before.to}, ${before.to}); key("Enter")`); await a.paint();
    await backspace(a);
    check(`${mode} ${alias}: Backspace after Enter restores the original control`, (await a.digest()) === original);
    for (let i = 0; i < 2; i++) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }

    for (const pos of new Set([start + 1, before.to])) {
      await a.ev(`select(${pos}, ${pos}); key("Enter", { shiftKey: true })`); await a.paint();
      const after = await a.ev(`field("${alias}")`);
      check(`${mode} ${alias}: Shift+Enter replaces the placeholder and leaves the caret after the break`,
        !after.placeholder && after.kinds.join() === "inline_atom" && (await a.ev("pm().state.selection.head")) === after.to, after);
      if (!after.placeholder) { await a.ev('key("z", { metaKey: true })'); await a.paint(); }
    }
    for (const action of ["Enter", "paste"]) {
      await a.ev(`select(${before.to}, ${before.to})`);
      if (action === "Enter") await a.ev('key("Enter")');
      else await paste(a, "first\nsecond");
      await a.paint();
      const field = await a.ev(`field("${alias}")`);
      const caret = await a.ev("pm().state.selection.head");
      const text = action === "Enter" ? "" : "firstsecond";
      check(`${mode} ${alias}: ${action} starts a second paragraph and leaves the caret there`,
        !field.placeholder && field.text === text && caret === start + 2 + text.length, { field, caret });
      await a.ev('key("z", { metaKey: true })'); await a.paint();
      check(`${mode} ${alias}: undo ${action} restores the placeholder`, (await a.digest()) === original);
    }
  }

  await a.ev('document.getElementById("track").click()');
  await checkFieldComposition(mode, a, "tracked", "City");
  await checkFieldSplit(mode, a, "tracked");
  for (const alias of ["Notes", "Product"]) {
    const before = await a.ev(`field("${alias}")`);
    await a.ev(`select(${before.to}, ${before.to})`);
    await backspace(a);
    check(`${mode} ${alias}: tracked Backspace beside the placeholder preserves the document`,
      (await a.digest()) === original && (await a.ev(`field("${alias}")`)).placeholder);
    await a.ev(`select(${before.to}, ${before.to}); key("Enter")`); await a.paint();
    await backspace(a);
    check(`${mode} ${alias}: tracking cancels the author's Enter and restores the placeholder`,
      (await a.ev(`field("${alias}")`)).placeholder && (await a.digest()) === original);
  }

  for (const alias of ["City", "Notes", "Product"]) {
    const before = await a.ev(`field("${alias}")`);
    const start = alias === "City" ? before.to : before.to - before.kinds.length;
    await a.ev(`select(${start}, ${start})`);
    for (const text of ["Ada", "!"]) {
      await a.send("Input.insertText", { text });
      await a.paint();
    }
    const field = await a.ev(`field("${alias}")`);
    check(`${mode} ${alias}: tracked typing before the placeholder keeps the caret after the insertion`,
      field.text === "Ada!" && (await a.ev("pm().state.selection.head")) === field.to, field);
  }

  await clickLeadingEdge("country");
  await a.send("Input.insertText", { text: "UK" }); await a.paint();
  await a.ev('select(field("Country").to - 2, field("Country").to)');
  await composeJapanese(a);
  check(`${mode} composing over the author's tracked text replaces the selected value`, (await a.ev('field("Country")')).text === "日本");
  await a.ev('select(field("Country").to - 2, field("Country").to)');
  await backspace(a);
  check(`${mode} canceling tracked Country text restores its prompt`, (await a.ev('field("Country")')).placeholder);
  await a.send("Input.insertText", { text: "NZ" }); await a.paint();
  check(`${mode} tracked retyping stays in Country beside Name`,
    (await a.ev('field("Country")')).text === "NZ" && (await a.ev('field("Name")')).text === "Ada");

  const errors = [...a.errors, ...(b?.errors ?? [])];
  check(`${mode}: no exceptions`, errors.length === 0, errors);
  check(`${mode}: no refusal`, (await notice()) === "", await notice());
}
