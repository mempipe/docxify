// The editor's own arithmetic, run in Node: node --test web/editor.test.ts

import assert from "node:assert/strict";
import { test } from "node:test";
import type { Mark, Node as PMNode } from "prosemirror-model";
import { AllSelection, EditorState, TextSelection } from "prosemirror-state";
import { changedRange, clipboardContent, copiedText, erasesHidden, hiddenArrow, hold, inParagraph, paragraphStyle, resolutionNotes, storySelection, tableCell, textChange, update } from "./editor.ts";
import { buildDoc, schema } from "./model.ts";
import type { InspectNode, NodeId, Point } from "./types.ts";

/** A view of one paragraph, `n1`, holding `text` in the text node `n3`. */
const view = (text: string) => {
  const leaf = schema.marks.leaf.create({ id: "n3" });
  const paragraph = schema.node("paragraph", { id: "n1", info: {} }, text ? [schema.text(text, [leaf])] : []);
  return schema.node("doc", null, [paragraph]);
};

test("a view change among equal characters is placed at the caret", () => {
  // A paragraph's content starts at position 1.
  assert.deepEqual(changedRange(view("aaaa"), view("aaaaa"), 3), { start: 2, endA: 2, endB: 3 });
  assert.deepEqual(changedRange(view("aaaa"), view("aaaaa"), 6), { start: 5, endA: 5, endB: 6 });
  assert.deepEqual(changedRange(view("aaaa"), view("aaa"), 2), { start: 2, endA: 3, endB: 2 });
  assert.deepEqual(changedRange(view("one two"), view("one 2"), 6), { start: 5, endA: 8, endB: 6 });
  assert.equal(changedRange(view("aaaa"), view("aaaa"), 1), null);
});

test("a caret that is not where the change ends leaves the comparison's answer", () => {
  assert.deepEqual(changedRange(view("abc"), view("abXc"), 1), { start: 3, endA: 3, endB: 4 });
});

test("the replacement command names the caret among equal letters", () => {
  const change = textChange(view("aaaa"), view("aaaaa"), 3);
  assert.deepEqual(change, { from: { node: "n3", offset: 1 }, to: { node: "n3", offset: 1 }, at: [2, 2], text: "a" });
});

test("a replacement after an emoji uses character offsets in the engine", () => {
  assert.deepEqual(textChange(view("😀ab"), view("😀Xb"), 4), {
    from: { node: "n3", offset: 1 }, to: { node: "n3", offset: 2 }, at: [3, 4], text: "X",
  });
});

test("an ordinary control returns whole, and a one-time control returns around its contents", () => {
  const text = (id: NodeId, value: string) => schema.text(value, [schema.marks.leaf.create({ id })]);
  const control = (temporary: boolean) => schema.node("inline_control", { id: "n3", temporary }, [text("n4", "John ")]);
  const line = (...content: PMNode[]) => schema.node("doc", null, [schema.node("paragraph", { id: "n1", info: {} }, content)]);
  const change = (from: PMNode, to: PMNode) => {
    const { tr } = EditorState.create({ doc: from });
    update(tr, 0, from.content.size, to);
    assert.ok(tr.doc.eq(to));
    return tr;
  };
  // The engine can give the name of a control's text to other text once the control is gone.
  const [before, after, reused] = [text("n2", "By "), text("n5", "Jones"), text("n4", "Jones")];
  change(line(before, reused), line(before, control(false), after));
  assert.equal(change(line(before, after), line(before, control(false), after)).steps.length, 1);
  assert.equal(change(line(before, control(false), after), line(before, after)).steps.length, 1);
  // A caret in the contents, after "Jo", stays there when the control returns.
  assert.equal(change(line(before, text("n4", "John "), after), line(before, control(true), after)).mapping.map(6), 7);
});

test("a held selection keeps both its ends as the engine names them, or nothing if one cannot be kept", () => {
  const paragraph = (id: string, leaf: string, text: string) =>
    schema.node("paragraph", { id, info: {} }, [schema.text(text, [schema.marks.leaf.create({ id: leaf })])]);
  const doc = schema.node("doc", null, [paragraph("n1", "n3", "First"), paragraph("n4", "n6", "Second one")]);
  const session = { sticky: (point: Point) => JSON.stringify(point) };
  const start = JSON.stringify({ node: "n3", offset: 0 });
  assert.deepEqual(hold(TextSelection.create(doc, 1), session), { anchor: start, head: start });
  // "Second", selected from its end back to the second paragraph's start at position 8.
  assert.deepEqual(hold(TextSelection.create(doc, 14, 8), session), {
    anchor: JSON.stringify({ node: "n6", offset: 6 }),
    head: JSON.stringify({ node: "n6", offset: 0 }),
  });
  const untilSecond = { sticky: (point: Point) => ("node" in point && point.node === "n3" ? "kept" : undefined) };
  assert.equal(hold(TextSelection.create(doc, 1, 14), untilSecond), null);
});

test("an empty editable text leaf resolves to its visible edge for a held caret", () => {
  const leaf = (id: NodeId, text: string) => ({ type: "text", id, support: "editable", text });
  const paragraph = (children: object[]) => ({
    id: "n1", type: "paragraph", support: "editable",
    children: [{ type: "run", id: "n2", support: "editable", children }],
  }) as unknown as InspectNode;
  for (const [children, edge] of [
    [[leaf("n3", "")], 1],
    [[leaf("n4", "😀"), leaf("n3", ""), leaf("n5", "B")], 3],
  ] as const) {
    const source = paragraph([...children]);
    const pm = buildDoc({ children: [source] } as InspectNode).firstChild!;
    const resolve = (node: NodeId, offset: number) => inParagraph(pm, 1, { node, offset }, { inspectNode: () => source });
    assert.equal(resolve("n3", 0), edge);
    assert.equal(resolve("n3", 1), null);
    assert.equal(resolve("n9", 0), null);
  }
});

test("typing at a restored marker stays on its side of an inline control", () => {
  const marker = (id: NodeId) => ({ id, type: "marker", support: "read_only" });
  const source = {
    id: "n1", type: "paragraph", support: "editable", children: [
      marker("n2"),
      { id: "n3", type: "content_control", support: "editable", children: [
        marker("n4"),
        { id: "n5", type: "run", support: "editable", children: [{ id: "n6", type: "text", text: "Ada", support: "editable" }] },
        marker("n7"),
      ] },
      marker("n8"),
    ],
  } as InspectNode;
  const doc = buildDoc({ children: [source] } as InspectNode);
  const state = EditorState.create({ doc });
  for (const [id, value, paragraph] of [
    ["n2", "Ada", "XAda"], ["n4", "XAda", "XAda"],
    ["n7", "AdaX", "AdaX"], ["n8", "Ada", "AdaX"],
  ] as const) {
    const pos = inParagraph(doc.firstChild!, 1, { after: id }, { inspectNode: () => source });
    assert.ok(pos !== null, id);
    const edited = state.tr.insertText("X", pos).doc.firstChild!;
    const control = edited.children.find((node) => node.type === schema.nodes.inline_control);
    assert.deepEqual([control?.textContent, edited.textContent], [value, paragraph], id);
  }
});

test("Select All uses paragraph endpoints and includes a table or control at a story edge", () => {
  const p = view("abc").firstChild!;
  const block = (type: string) => schema.node("block_atom", { id: "n9", node: { type } });
  const select = (...children: (typeof p)[]) => storySelection(new AllSelection(schema.node("doc", null, children)));
  const text = select(p, p, block("section"));
  assert.ok(text instanceof TextSelection);
  assert.deepEqual([text.from, text.to], [1, 9]);
  assert.ok(select(block("content_control"), p) instanceof AllSelection);
  assert.ok(select(p, schema.node("table", { id: "n8", info: {} }), block("section")) instanceof AllSelection);
  assert.ok(select(block("section")) instanceof AllSelection);
});

test("a copy holds what the body shows: a tracked deletion's words stay out, at any depth", () => {
  const node = (type: string, rest: object = {}, children?: object[]) => ({ type, id: "n9", support: "read_only", ...rest, children }) as unknown as InspectNode;
  const atom = (inner: InspectNode) => schema.node("inline_atom", { id: inner.id, node: inner });
  const deleted = node("revision", { change: "del" }, [node("run", {}, [node("deleted_text", { text: "First" })])]);
  const moved = node("revision", { change: "moveFrom" }, [node("run", {}, [node("text", { text: "Moved" })])]);
  const inserted = node("revision", { change: "ins" }, [node("run", {}, [node("text", { text: "added" })])]);
  const control = node("content_control", {}, [
    node("run", {}, [node("text", { text: "Ada" }), node("tab"), node("text", { text: "L" }), node("break")]),
    deleted,
    node("run", { effective: { hidden: true } }, [node("text", { text: "hidden in control" })]),
    node("run", {}, [node("text", { text: "end" })]),
  ]);
  const leaf = schema.marks.leaf.create({ id: "n3" });
  const paragraph = (...content: Parameters<typeof schema.node>[2][]) => schema.node("paragraph", { id: "n1", info: {} }, content.flat() as never);
  const doc = schema.node("doc", null, [
    paragraph(atom(deleted), schema.text(" paragraph.", [leaf]), atom(moved), schema.text("hidden", [schema.marks.run.create({ info: { effective: { hidden: true } } })])),
    paragraph(atom(inserted), atom(control)),
  ]);
  const copy = clipboardContent(doc.content);
  assert.equal(copiedText(copy), " paragraph.\naddedAda\tL\nend");
});

test("arrow keys give hidden text no caret stop, and stop before it, as Word does", () => {
  const hidden = schema.marks.run.create({ info: { effective: { hidden: true } } });
  const text = (value: string, id: string, ...marks: Mark[]) => schema.text(value, [schema.marks.leaf.create({ id }), ...marks]);
  const paragraph = (id: string, ...content: PMNode[]) => schema.node("paragraph", { id, info: {} }, content);
  // Positions: AB 1-3, secret 3-9, 😀C 9-12 | D 14-15, xy 15-17 | EF 19-21, zz 21-23.
  const doc = schema.node("doc", null, [
    paragraph("n1", text("AB", "n2"), text("secret", "n3", hidden), text("😀C", "n4")),
    paragraph("n5", text("D", "n6"), text("xy", "n7", hidden)),
    paragraph("n8", text("EF", "n9"), text("zz", "n10", hidden)),
  ]);
  const arrow = (pos: number, step: -1 | 1) => hiddenArrow(EditorState.create({ doc, selection: TextSelection.create(doc, pos) }), step);
  assert.equal(arrow(2, 1), null);
  assert.equal(arrow(2, -1), null);
  assert.deepEqual(arrow(3, 1), { skip: 9 });
  assert.deepEqual(arrow(6, 1), { skip: 9 });
  assert.deepEqual(arrow(11, -1), { stop: 3 });
  assert.deepEqual(arrow(9, -1), { skip: 3 });
  assert.deepEqual(arrow(6, -1), { skip: 3 });
  assert.equal(arrow(12, -1), null);
  assert.deepEqual(arrow(15, 1), { skip: 17 });
  assert.deepEqual(arrow(19, -1), { stop: 15 });
  assert.equal(arrow(20, -1), null);
  // Word does not move past hidden text that ends the story.
  assert.deepEqual(arrow(21, 1), { stop: 21 });
  assert.deepEqual(arrow(22, 1), { stop: 21 });
});

test("Delete and Backspace beside hidden text erase nothing, as in Word", () => {
  const hidden = schema.marks.run.create({ info: { effective: { hidden: true } } });
  const text = (value: string, id: string, ...marks: Mark[]) => schema.text(value, [schema.marks.leaf.create({ id }), ...marks]);
  // Positions: AB 1-3, secret 3-9, CD 9-11.
  const doc = schema.node("doc", null, [
    schema.node("paragraph", { id: "n1", info: {} }, [text("AB", "n2"), text("secret", "n3", hidden), text("CD", "n4")]),
  ]);
  const erases = (from: number, to: number, back: boolean) =>
    erasesHidden(EditorState.create({ doc, selection: TextSelection.create(doc, from, to) }), back);
  assert.equal(erases(3, 3, false), true);
  assert.equal(erases(9, 9, true), true);
  assert.equal(erases(3, 3, true), false);
  assert.equal(erases(9, 9, false), false);
  assert.equal(erases(6, 6, true), true);
  // A selection is left to the deletion path, where the engine keeps hidden text at its start.
  assert.equal(erases(2, 10, true), false);
});

test("the caret after a table edit goes to the cell in the new row or column, whatever is merged around it", () => {
  const cell = (text: string, column: number, spans: { colspan?: number; rowspan?: number } = {}, ...inside: PMNode[]) =>
    schema.node("cell", { id: text, info: {}, column, ...spans }, [schema.node("paragraph", { id: text, info: {} }, [schema.text(text)]), ...inside]);
  const row = (id: string, ...cells: PMNode[]) => schema.node("row", { id, info: {} }, cells);
  const table = (id: string, ...rows: PMNode[]) => schema.node("table", { id, info: {} }, rows);
  const bookmark = (id: string) => schema.node("block_atom", { id, node: {} });
  const doc = schema.node("doc", null, [
    schema.node("paragraph", { id: "p", info: {} }, [schema.text("Before")]),
    table("n1",
      bookmark("m1"),
      row("r0", cell("title", 0, { colspan: 2 }), cell("top", 2)),
      bookmark("m2"),
      row("r1", cell("a", 0, { rowspan: 2 }, table("n2", row("r3", cell("inner", 1)))), cell("b", 1), cell("c", 2)),
      row("r2", cell("d", 1), cell("e", 2, { rowspan: 2 })),
      row("r4", cell("f", 0), cell("g", 1))),
  ]);
  const text = (id: string, to: Parameters<typeof tableCell>[2]) => {
    const at = tableCell(doc, id, to);
    return at === null ? null : doc.resolve(at).parent.firstChild!.textContent;
  };
  assert.equal(text("n1", { row: 0 }), "title");
  assert.equal(text("n1", { row: 1 }), "a");
  // The merged cell above covers the start of this row, and Word types there.
  assert.equal(text("n1", { row: 2 }), "a");
  assert.equal(text("n1", { row: 3 }), "f");
  assert.equal(text("n1", { column: 2 }), "top");
  // The title covers this column, so the first cell that starts there is below it.
  assert.equal(text("n1", { column: 1 }), "b");
  // The last column was removed.
  assert.equal(text("n1", { column: 3 }), "top");
  assert.equal(text("n2", { row: 0 }), "inner");
});

test("each reason the reader reports is told to the person once, in plain words", () => {
  const reasons = [
    "merge_start_row",
    "last_row",
    "merge_start_row",
    "merge_start_wrapper",
    "last_column",
    "source_grid",
  ] as const;
  assert.deepEqual(resolutionNotes(reasons), [
    "A row is visible because a merged cell below still needs it.",
    "A table keeps its last row.",
    "A content control is visible because a merged cell below still needs it.",
    "A table keeps its last column.",
    "A table shows its original columns because a row does not fit the changed ones.",
  ]);
  assert.deepEqual(resolutionNotes([]), []);
});

test("the style picker reads the style in effect, not the ID a paragraph writes", () => {
  const paragraph = (id: string, info: object) =>
    schema.node("paragraph", { id, info }, [schema.text("Text", [schema.marks.leaf.create({ id: `${id}t` })])]);
  const picked = (...infos: object[]) => {
    const doc = schema.node("doc", null, infos.map((info, i) => paragraph(`n${i}`, info)));
    return paragraphStyle(EditorState.create({ doc, selection: new AllSelection(doc) }));
  };
  // One paragraph names the default style, one inherits it, and one names a style the file lacks.
  const normal = [{ style: "Normal", effective_style: "Normal" }, { effective_style: "Normal" }, { style: "Missing", effective_style: "Normal" }];
  assert.equal(picked(...normal), "Normal");
  assert.equal(picked(...normal, { style: "Title", effective_style: "Title" }), null);
});

test("a control people type in holds text to edit, its placeholder is not text, and its cells are the row's", () => {
  const node = (type: string, id: string, rest: object = {}, children?: object[]) => ({ type, id, support: "editable", ...rest, children });
  const run = (id: string, text: string, support = "editable") => node("run", id, { support }, [node("text", `${id}t`, { text, support })]);
  const control = (id: string, placeholder: boolean, children: object[], support = "editable") =>
    node("content_control", id, { support, placeholder, control: { type: "rich_text" } }, children);
  const paragraph = (id: string, children: object[]) => node("paragraph", id, {}, children);
  const story = (...children: object[]) => buildDoc({ children } as unknown as InspectNode);

  const typing = story(control("n1", false, [paragraph("n2", [run("n3", "Ada")])])).firstChild!;
  assert.equal(typing.type, schema.nodes.control);
  assert.equal(typing.firstChild!.firstChild!.text, "Ada");
  // The engine gives a placeholder as content nobody edits, so it is an atom wherever it is drawn again.
  const placeholder = story(control("n1", true, [paragraph("n2", [run("n3", "Click here", "read_only")])])).firstChild!;
  assert.equal(placeholder.firstChild!.firstChild!.type, schema.nodes.inline_atom);
  assert.equal(story(control("n1", false, [paragraph("n2", [])], "read_only")).firstChild!.type, schema.nodes.block_atom);

  const inline = (placeholder: boolean) => story(paragraph("n1", [control("n2", placeholder, [run("n3", "Ada")])])).firstChild!.firstChild!;
  assert.equal(inline(false).type.name, "inline_control");
  assert.equal(inline(false).firstChild?.text, "Ada");
  assert.equal(inline(true).type.name, "inline_control");
  assert.equal(inline(true).content.size, 0);
  assert.equal(inline(true).attrs.id, "n2");

  const cell = (id: string) => node("cell", id, { grid_span: 1 }, [paragraph(`${id}p`, [])]);
  const row = node("row", "n5", {}, [cell("n6"), control("n7", false, [cell("n8")])]);
  const cells = { n6: { column: 0, rows: 1 }, n8: { column: 1, rows: 1 } };
  const table = story(node("table", "n4", { cells }, [row])).firstChild!;
  const drawn: string[] = [];
  table.firstChild!.forEach((c) => void drawn.push(`${c.type.name} ${c.attrs.id} ${c.attrs.column}`));
  assert.deepEqual(drawn, ["cell n6 0", "cell n8 1"]);
});
