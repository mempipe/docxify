// A session over a real replica, run in Node after the package is built:
// node --test src/session.test.ts

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { alone } from "./collab.ts";
import { loadDocxEngine } from "./engine.ts";
import type { InspectNode, NodeId } from "./types.ts";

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
