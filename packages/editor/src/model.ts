// The editor's view model: one ProseMirror document per story, built from
// the engine's inspection. Nodes carry the engine's view of themselves as
// data, so the layout reads the same resolved properties the engine gives,
// and nothing here decides how anything is drawn.

import { DOMSerializer, type DOMOutputSpec, type Mark, type Node as PMNode, type ResolvedPos, Schema } from "prosemirror-model";
import type { InspectNode, NodeId } from "./types.ts";

/** The engine's view of a node, without its children. */
export type Info<T extends InspectNode["type"] = InspectNode["type"]> = Omit<
  Extract<InspectNode, { type: T }>,
  "children" | "paragraph_text"
>;

const info = (node: InspectNode) => {
  const { children: _children, paragraph_text: _text, ...rest } = node as InspectNode & { paragraph_text?: string };
  return rest;
};

/** Revisions drawn in the margin, outside the editable body text. */
export const removedRevision = (node: InspectNode): boolean =>
  node.type === "revision" && (node.change === "del" || node.change === "moveFrom");

/**
 * Text an atom shows, for the hidden input view and assistive technology.
 * With `body`, only what the page's body shows of it: text a tracked change
 * deleted or moved away is drawn in a balloon beside the page.
 */
export const atomText = (node: InspectNode, body = false): string => {
  if (body && node.type === "run" && node.effective?.hidden) return "";
  if (body && removedRevision(node)) return "";
  if (node.type === "text" || node.type === "deleted_text") return node.text;
  if (node.type === "opaque") return node.text_preview ?? "";
  if (node.type === "break") return "\n";
  if (node.type === "tab") return "\t";
  if (node.type === "drawing") return node.description ?? node.name ?? "";
  if (node.type === "note_reference" || node.type === "note_mark") return node.number ?? "";
  const children = node.children ?? [];
  const separator = children.some((child) => child.type === "paragraph" || child.type === "row") ? "\n"
    : node.type === "row" ? "\t" : "";
  return children.map((child) => atomText(child, body)).join(separator);
};

const cellAttrs = (node: PMNode) => ({
  "data-node": node.attrs.id,
  ...(node.attrs.colspan > 1 && { colspan: node.attrs.colspan }),
  ...(node.attrs.rowspan > 1 && { rowspan: node.attrs.rowspan }),
});

const readOnlyCellDOM = (body = false) => (node: PMNode): DOMOutputSpec =>
  ["td", { ...cellAttrs(node), contenteditable: "false" }, atomText(node.attrs.node, body)];

const inlineControlDOM = (input: boolean) => (node: PMNode): DOMOutputSpec => {
  const attrs = { class: "inline-control", "data-node": node.attrs.id };
  if (!input) return ["span", attrs, 0];
  const prompt = node.attrs.prompt;
  const label = prompt?.placeholder
    ? [prompt.alias, atomText(prompt, true)].filter(Boolean).join(", ")
    : "";
  // Native composition can cross an inline span boundary. An uneditable
  // character on each side keeps the browser inside the chosen text container.
  const edge: DOMOutputSpec = ["span", { contenteditable: "false", "aria-hidden": "true" }, "\u200b"];
  return ["span", { ...attrs, ...(node.attrs.temporary && { "data-temporary": "" }), ...(label && { role: "group", "aria-label": label }) }, edge, ["span", { class: "control-value" }, 0], edge];
};

const atomDOM = (tag: "div" | "span", body = false) => (node: PMNode) => {
  const dom = document.createElement(tag);
  dom.dataset.node = node.attrs.id;
  dom.contentEditable = "false";
  dom.textContent = atomText(node.attrs.node, body);
  return dom;
};

export const schema = new Schema({
  nodes: {
    doc: { content: "block*" },
    paragraph: {
      group: "block",
      content: "inline*",
      attrs: {
        id: {},
        tag: { default: "p" },
        info: {},
        // The list numbering the marker is counted from, and the marker.
        list: { default: null },
        marker: { default: null },
      },
      toDOM: (node) => [node.attrs.tag, { "data-node": node.attrs.id }, 0],
    },
    table: {
      group: "block",
      content: "(row | block_atom)*",
      attrs: { id: {}, info: {} },
      toDOM: (node) => ["table", { "data-node": node.attrs.id }, ["tbody", 0]],
    },
    row: {
      content: "(cell | read_only_cell | block_atom)*",
      attrs: { id: {}, info: {} },
      toDOM: (node) => ["tr", { "data-node": node.attrs.id }, 0],
    },
    cell: {
      content: "block*",
      isolating: true,
      attrs: { id: {}, info: {}, column: {}, colspan: { default: 1 }, rowspan: { default: 1 } },
      toDOM: (node) => ["td", cellAttrs(node), 0],
    },
    read_only_cell: {
      atom: true, selectable: false,
      attrs: { id: {}, node: {}, column: {}, colspan: {}, rowspan: {} },
      toDOM: readOnlyCellDOM(),
    },
    // A content control people type in, around blocks.
    control: {
      group: "block",
      content: "block*",
      isolating: true,
      attrs: { id: {}, temporary: { default: false } },
      toDOM: (node) => ["div", { "data-node": node.attrs.id }, 0],
    },
    inline_control: {
      group: "inline", inline: true, content: "(text | inline_atom)*", selectable: false,
      attrs: { id: {}, temporary: { default: false }, prompt: { default: null } },
      toDOM: inlineControlDOM(true),
      parseDOM: [{
        tag: "span.inline-control[data-node]",
        getAttrs: (dom) => ({ id: dom.dataset.node, temporary: dom.dataset.temporary !== undefined }),
        // A browser-rebuilt span still holds the noneditable edge characters outside its value.
        contentElement: (dom) => dom.querySelector<HTMLElement>(".control-value") ?? dom,
      }],
    },
    block_atom: { group: "block", atom: true, selectable: false, attrs: { id: {}, node: {} }, toDOM: atomDOM("div") },
    inline_atom: {
      group: "inline",
      inline: true,
      atom: true,
      selectable: false,
      attrs: { id: {}, node: {} },
      toDOM: atomDOM("span"),
    },
    text: { group: "inline" },
  },
  // The parse rules let ProseMirror read back DOM the browser re-created while
  // typing. Without them such text would lose its leaf and could be credited
  // to a neighbouring text node.
  marks: {
    link: {
      attrs: { id: {}, target: { default: null } },
      toDOM: (mark) => ["a", { "data-node": mark.attrs.id, title: mark.attrs.target ?? "" }, 0],
      parseDOM: [{ tag: "a[data-node]", getAttrs: (dom) => ({ id: dom.dataset.node, target: dom.title || null }) }],
    },
    run: {
      attrs: { info: {} },
      toDOM: (mark) => ["span", { "data-run": JSON.stringify(mark.attrs.info) }, 0],
      parseDOM: [{ tag: "span[data-run]", getAttrs: (dom) => ({ info: JSON.parse(dom.dataset.run!) }) }],
    },
    leaf: {
      attrs: { id: {} },
      toDOM: (mark) => ["span", { "data-node": mark.attrs.id, class: "t" }, 0],
      parseDOM: [{ tag: "span.t[data-node]", getAttrs: (dom) => ({ id: dom.dataset.node }) }],
    },
    // A tracked insertion an edit made, whose text stays editable.
    revision: {
      attrs: { id: {}, author: { default: null }, date: { default: null } },
      toDOM: (mark) => ["ins", { "data-node": mark.attrs.id, title: mark.attrs.author ?? "", "data-date": mark.attrs.date ?? "" }, 0],
      parseDOM: [
        {
          tag: "ins[data-node]",
          getAttrs: (dom) => ({ id: dom.dataset.node, author: dom.title || null, date: dom.dataset.date || null }),
        },
      ],
    },
  },
});

/** Serialize the same table and paragraph structure, with only the body text of preserved atoms. */
export const clipboardSerializer = new DOMSerializer(
  {
    ...DOMSerializer.nodesFromSchema(schema),
    inline_control: inlineControlDOM(false),
    read_only_cell: readOnlyCellDOM(true),
    block_atom: atomDOM("div", true),
    inline_atom: atomDOM("span", true),
  },
  DOMSerializer.marksFromSchema(schema),
);

/** The tracked insertion an edit made that holds a view node: who made it, and when. */
export const insertionOf = (node: PMNode | null | undefined): { author: string | null; date: string | null } | undefined =>
  node ? schema.marks.revision.isInSet(node.marks)?.attrs as { author: string | null; date: string | null } | undefined : undefined;

export const leafOf = (node: PMNode | null | undefined): NodeId | undefined =>
  node ? schema.marks.leaf.isInSet(node.marks)?.attrs.id : undefined;

/** Where a hyperlink points as the engine names it: its target, and `#` before a place in the document. */
export const hrefOf = (link: { target?: string; anchor?: string }): string | null =>
  link.anchor !== undefined ? `${link.target ?? ""}#${link.anchor}` : (link.target ?? null);

/** Whether a preserved block exposes visible content that Backspace can target. */
export const drawn = (node: InspectNode): boolean => node.type === "content_control" && (node.children ?? []).some((child) => child.type === "paragraph" || child.type === "table" || drawn(child));

/** Kinds that hold nothing a reader sees: they get no position in the view. */
export const invisibleInline = (node: InspectNode): boolean => node.type === "marker" || node.type === "field_code";

/** Whether an inline node is in a run Word hides, so the page draws none of it. */
export const isHidden = (node: PMNode | null | undefined): boolean =>
  !!node && !!schema.marks.run.isInSet(node.marks)?.attrs.info.effective?.hidden;

/** The position past the hidden content after (1) or before (-1) `pos`, or `pos` if there is none. */
export function pastHidden(doc: PMNode, pos: number, step: -1 | 1): number {
  for (;;) {
    const $pos = doc.resolve(pos);
    const node = step < 0 ? $pos.nodeBefore : $pos.nodeAfter;
    if (!node || !isHidden(node)) return pos;
    pos += step * node.nodeSize;
  }
}

/** The paragraph containing a position, including one inside an inline control. */
export function paragraphDepth($pos: ResolvedPos): number | null {
  for (let depth = $pos.depth; depth > 0; depth--) {
    if ($pos.node(depth).type === schema.nodes.paragraph) return depth;
  }
  return null;
}

/** Whether people type in a content control. */
export const typedIn = (node: InspectNode): node is Extract<InspectNode, { type: "content_control" }> =>
  node.type === "content_control" && node.support === "editable";

/**
 * Builds blocks as ProseMirror nodes. Every block of a story, table cell or
 * content control people type in becomes one node, an atom if it is not a
 * paragraph, table or such a control, so a container's children are the
 * engine's and a splice of them applies by index.
 */
export function blocks() {
  const { nodes, marks } = schema;

  const inline = (node: InspectNode, outer: readonly Mark[], out: PMNode[]) => {
    const kids = (m: readonly Mark[]) => node.children?.forEach((c) => inline(c, m, out));
    switch (node.type) {
      case "content_control": {
        if (!typedIn(node)) break;
        const value: PMNode[] = [];
        if (!node.placeholder) node.children?.forEach((child) => inline(child, outer, value));
        out.push(nodes.inline_control.create({ id: node.id, temporary: !!node.temporary, prompt: value.length ? null : node }, value));
        return;
      }
      case "run":
        return kids(marks.run.create({ info: info(node) }).addToSet(outer));
      case "hyperlink":
        return kids(marks.link.create({ id: node.id, target: hrefOf(node) }).addToSet(outer));
      // An insertion an edit made holds text to edit; a deletion, or one the
      // document came with, is kept whole.
      case "revision":
        if (node.support !== "editable" || node.change !== "ins") break;
        return kids(marks.revision.create({ id: node.id, author: node.author ?? null, date: node.date ?? null }).addToSet(outer));
      case "text":
        if (node.support !== "editable") break;
        if (node.text) out.push(schema.text(node.text, marks.leaf.create({ id: node.id }).addToSet(outer)));
        return;
    }
    if (!invisibleInline(node)) out.push(nodes.inline_atom.create({ id: node.id, node }, null, outer));
  };

  const block = (node: InspectNode): PMNode => {
    switch (node.type) {
      case "paragraph": {
        const content: PMNode[] = [];
        node.children?.forEach((c) => inline(c, [], content));
        const level = node.heading_level ? Math.min(node.heading_level, 6) : 0;
        const attrs = {
          id: node.id,
          tag: level ? `h${level}` : "p",
          info: info(node),
          list: node.list ?? null,
          marker: node.list?.marker ?? null,
        };
        return nodes.paragraph.create(attrs, content);
      }
      case "content_control":
        if (!typedIn(node)) break;
        return nodes.control.create({ id: node.id, temporary: !!node.temporary }, (node.children ?? []).map(block));
      case "table": {
        const rows = (node.children ?? []).map((row) => {
          if (row.type !== "row") return block(row);
          const cells: PMNode[] = [];
          const add = (cell: InspectNode, readOnly: boolean) => {
            if (cell.type !== "cell") {
              cells.push(block(cell));
              return;
            }
            const { column, rows: rowspan } = node.cells[cell.id];
            if (rowspan === 0) return;
            const attrs = { id: cell.id, colspan: cell.grid_span, rowspan, column };
            cells.push(readOnly
              ? nodes.read_only_cell.create({ ...attrs, node: cell })
              : nodes.cell.create({ ...attrs, info: info(cell) }, (cell.children ?? []).map(block)));
          };
          for (const child of row.children ?? []) {
            if (child.type === "content_control") {
              for (const cell of child.children ?? []) add(cell, child.support !== "editable");
            } else add(child, false);
          }
          return nodes.row.create({ id: row.id, info: info(row) }, cells);
        });
        return nodes.table.create({ id: node.id, info: info(node) }, rows);
      }
    }
    return nodes.block_atom.create({ id: node.id, node });
  };
  return block;
}

/** One story as a ProseMirror document. */
export function buildDoc(story: InspectNode): PMNode {
  return schema.nodes.doc.create(null, (story.children ?? []).map(blocks()));
}
