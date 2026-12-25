// A session over a real replica, run in Node after the package is built:
// node --test src/session.test.ts

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { authorColor } from "./colors.ts";
import { alone, ReplicaSession } from "./collab.ts";
import { Y } from "./collab-deps.ts";
import { EditorState, TextSelection, type Transaction } from "prosemirror-state";
import type { Editor } from "./editor.ts";
import { loadDocxEngine } from "./engine.ts";
import { schema } from "./model.ts";
import type { InspectNode, NodeId, Point } from "./types.ts";

const engine = await loadDocxEngine(readFileSync(new URL("./pkg/docx_engine_wasm_bg.wasm", import.meta.url)));
const base = new Uint8Array(readFileSync(new URL("../../../fixtures/generated/simple-paragraphs.docx", import.meta.url)));

function* walk(node: InspectNode): Generator<InspectNode> {
  yield node;
  for (const child of node.children ?? []) yield* walk(child);
}

function open() {
  const refusals: string[] = [];
  const session = alone(engine, base, { refused: (reason) => refusals.push(reason) }, () => {});
  const leaf = [...walk(session.replica.inspect().stories[0])].find((n) => n.type === "text")!.id as NodeId;
  const type = () => session.apply([{ command: "replace_range", from: { node: leaf, offset: 0 }, to: { node: leaf, offset: 0 }, text: "X" }]);
  return { session, leaf, type, text: () => session.replica.text(leaf) };
}

test("the engine gives the third-party notices the package ships", () => {
  const notices = engine.notices();
  assert.match(notices, /^# Third-party notices\n/);
  assert.match(notices, /\n## roxmltree /);
  assert.equal(notices, readFileSync(new URL("../NOTICES.md", import.meta.url), "utf8"));
});

test("a view-only session refuses an edit and leaves the document as it was", () => {
  const { session, type, text } = open();
  const before = text();
  session.viewOnly = true;
  assert.throws(type, /view only/i);
  assert.equal(text(), before);
  assert.equal(session.replica.takeUpdate(), undefined);
});

test("a view-only session does not undo or redo", () => {
  const { session, type, text } = open();
  type();
  const edited = text();
  session.viewOnly = true;
  assert.equal(session.undo(), false);
  assert.equal(text(), edited);
  session.viewOnly = false;
  assert.equal(session.undo(), true);
  session.viewOnly = true;
  assert.equal(session.redo(), false);
  assert.notEqual(text(), edited);
});

test("a session that leaves view-only edits again", () => {
  const { session, type, text } = open();
  const before = text();
  session.viewOnly = true;
  session.viewOnly = false;
  type();
  assert.notEqual(text(), before);
});

test("a session the server made read-only stays view-only, whatever asks it to edit", () => {
  const session = new ReplicaSession(engine.seed(7, base), { refused() {} }, () => {}, undefined, { canEdit: false });
  const leaf = [...walk(session.replica.inspect().stories[0])].find((n) => n.type === "text")!.id as NodeId;
  assert.equal(session.viewOnly, true);
  session.viewOnly = false;
  assert.equal(session.viewOnly, true);
  assert.throws(() => session.apply([{ command: "replace_range", from: { node: leaf, offset: 0 }, to: { node: leaf, offset: 0 }, text: "X" }]), /view only/i);
});

test("an editor that is detached is not redrawn", () => {
  const { session, type } = open();
  let drawn = 0;
  const editor = { story: session.replica.inspect().stories[0].id, view: { composing: false }, redraw: () => drawn++, splice: () => drawn++, position: () => null, carets() {} } as unknown as Editor;
  session.attach(editor);
  type();
  session.refresh();
  assert.ok(drawn > 0);
  session.detach(editor);
  drawn = 0;
  type();
  session.undo();
  assert.equal(drawn, 0);
});

test("undo and redo put back the selection of the change they reach, past changes someone else left nothing of", () => {
  const { session, leaf } = open();
  const { replica } = session;
  const peer = engine.join(8, base, replica.snapshot());
  const placed: number[] = [];
  const doc = schema.node("doc", null, [schema.node("paragraph", { id: "n1", info: {} }, [schema.text("First")])]);
  const view = {
    composing: false,
    state: EditorState.create({ doc }),
    dispatch(tr: Transaction) {
      this.state = this.state.apply(tr);
      if (tr.selectionSet) placed.push(tr.selection.head);
    },
  };
  // Where the caret is in the text shows as where it is in this view's one paragraph.
  const position = (_: NodeId, point: Point) => ("offset" in point ? point.offset + 1 : null);
  session.attach({ view, position, redraw() {}, splice() {}, carets() {} } as unknown as Editor);
  const at = (offset: number) => ({ node: leaf, offset });
  const caret = (offset: number) => {
    const token = replica.sticky(at(offset))!;
    return { anchor: token, head: token };
  };
  const type = (offset: number, text: string) => {
    const before = caret(offset);
    session.apply([{ command: "replace_range", from: at(offset), to: at(offset), text }]);
    session.refresh();
    session.record({ before, after: caret(offset + text.length) });
  };
  const last = () => placed.splice(0).at(-1);
  type(1, "ab");
  type(4, "cd");
  // Someone else deletes what the second change typed, so nothing of it is left to undo.
  peer.applyUpdate(replica.snapshot());
  peer.apply([{ command: "replace_range", from: at(4), to: at(6), text: "" }]);
  replica.applyUpdate(peer.takeUpdate()!);
  assert.deepEqual(replica.history(), { undo: 2, redo: 0 });
  assert.equal(session.undo(), true);
  assert.deepEqual(replica.history(), { undo: 0, redo: 1 });
  assert.equal(last(), 2);
  assert.equal(session.redo(), true);
  assert.equal(last(), 4);
  // A change nothing recorded a selection for leaves the caret, and the one before it keeps its own.
  session.apply([{ command: "replace_range", from: at(0), to: at(0), text: "Z" }]);
  session.undo();
  assert.equal(last(), undefined);
  session.undo();
  assert.equal(last(), 2);
});

test("undo and redo select again only if nobody else changed the document since the edit", () => {
  const replica = engine.seed(7, base);
  const ydoc = new Y.Doc();
  Y.applyUpdate(ydoc, replica.snapshot());
  const session = new ReplicaSession(replica, { refused() {} }, () => {}, { ydoc, awareness: null });
  const leaf = [...walk(replica.inspect().stories[0])].find((n) => n.type === "text")!.id as NodeId;
  const doc = schema.node("doc", null, [schema.node("paragraph", { id: "n1", info: {} }, [schema.text("First paragraph.")])]);
  const view = { composing: false, state: EditorState.create({ doc }), dispatch(tr: Transaction) { this.state = this.state.apply(tr); } };
  let shown = true;
  const position = (_: NodeId, point: Point) => (shown && "offset" in point ? point.offset + 1 : null);
  session.attach({ view, position, redraw() {}, splice() {}, carets() {} } as unknown as Editor);
  const at = (offset: number) => ({ node: leaf, offset });
  const deleting = (from: number, to: number) => [{ command: "replace_range" as const, from: at(from), to: at(to), text: "" }];
  const selection = () => [view.state.selection.anchor - 1, view.state.selection.head - 1];
  // "rst" is selected before the last letter is deleted, and after it.
  const held = { anchor: replica.sticky(at(2))!, head: replica.sticky(at(5))! };
  session.apply(deleting(14, 15));
  session.refresh();
  session.record({ before: held, after: held });
  session.undo();
  assert.deepEqual(selection(), [2, 5]);
  view.state = EditorState.create({ doc });
  session.redo();
  assert.deepEqual(selection(), [2, 5]);
  // Someone else deletes "t p" and puts it back.
  const peer = engine.join(8, base, replica.snapshot());
  peer.apply(deleting(4, 7));
  peer.undo();
  Y.applyUpdate(ydoc, peer.takeUpdate()!);
  session.resume();
  for (const step of [session.undo, session.redo]) {
    view.state = EditorState.create({ doc });
    step();
    const [anchor, head] = selection();
    assert.equal(anchor, head);
    assert.equal(head, 7);
  }
  // The place is gone, and the undo before this one left something selected.
  shown = false;
  view.state = EditorState.create({ doc, selection: TextSelection.create(doc, 3, 6) });
  session.undo();
  assert.deepEqual(selection(), [5, 5]);
});

test("undo in one story leaves what is selected in another", () => {
  const { session, leaf } = open();
  const doc = schema.node("doc", null, [schema.node("paragraph", { id: "n1", info: {} }, [schema.text("First paragraph.")])]);
  const show = (position: Editor["position"]) => {
    const view = {
      state: EditorState.create({ doc, selection: TextSelection.create(doc, 3, 6) }),
      dispatch(tr: Transaction) { this.state = this.state.apply(tr); },
    };
    session.attach({ view, position, redraw() {}, splice() {}, carets() {} } as unknown as Editor);
    return () => [view.state.selection.anchor, view.state.selection.head];
  };
  const footer = show(() => null);
  const body = show((_, point) => ("offset" in point ? point.offset + 1 : null));
  const token = session.sticky({ node: leaf, offset: 0 })!;
  const caret = { anchor: token, head: token };
  session.apply([{ command: "replace_range", from: { node: leaf, offset: 0 }, to: { node: leaf, offset: 0 }, text: "X" }]);
  session.refresh();
  session.record({ before: caret, after: caret });
  for (const step of [session.undo, session.redo]) {
    step();
    assert.deepEqual(footer(), [3, 6]);
    assert.equal(body()[0], body()[1]);
  }
});

test("a session's palette gives its people their colours", () => {
  const session = alone(engine, base, { refused() {} }, () => {}, { palette: ["#123456"] });
  assert.equal(session.palette?.[0], "#123456");
  assert.equal(authorColor("Ada", session.palette), "#123456");
});
